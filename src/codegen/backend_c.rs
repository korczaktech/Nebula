use super::ir::*;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErroBackend {
    pub codigo: &'static str,
    pub mensagem: String,
}

impl std::fmt::Display for ErroBackend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.codigo, self.mensagem)
    }
}

impl std::error::Error for ErroBackend {}

struct Gerador<'a> {
    programa: &'a ProgramaIr,
    saida: String,
    nivel: usize,
    temporario: usize,
    enums: HashSet<String>,
    tipos_exibicao: HashSet<String>,
}

impl<'a> Gerador<'a> {
    fn novo(programa: &'a ProgramaIr) -> Self {
        let enums = programa.declaracoes.iter().filter_map(|d| {
            if let DeclaracaoIr::Enumeracao { nome, .. } = d { Some(nome.clone()) } else { None }
        }).collect();
        Self {
            programa,
            saida: String::new(),
            nivel: 0,
            temporario: 0,
            enums,
            tipos_exibicao: HashSet::new(),
        }
    }

    fn linha(&mut self, texto: impl AsRef<str>) {
        for _ in 0..self.nivel { self.saida.push_str("    "); }
        self.saida.push_str(texto.as_ref());
        self.saida.push('\n');
    }

    fn temporario(&mut self, prefixo: &str) -> String {
        self.temporario += 1;
        format!("nb_{prefixo}_{}", self.temporario)
    }

    fn identificador(nome: &str) -> String {
        let mut resultado = String::from("nb_");
        for caractere in nome.chars() {
            if caractere.is_ascii_alphanumeric() || caractere == '_' {
                resultado.push(caractere);
            } else {
                resultado.push('_');
            }
        }
        resultado
    }

    fn tipo(tipo: &TipoIr) -> Result<String, ErroBackend> {
        let resultado = match tipo {
            TipoIr::Inteiro { sinalizado: true, largura: 8 } => "int8_t".into(),
            TipoIr::Inteiro { sinalizado: true, largura: 16 } => "int16_t".into(),
            TipoIr::Inteiro { sinalizado: true, largura: 32 } => "int32_t".into(),
            TipoIr::Inteiro { sinalizado: true, largura: 64 } => "int64_t".into(),
            TipoIr::Inteiro { sinalizado: false, largura: 8 } => "uint8_t".into(),
            TipoIr::Inteiro { sinalizado: false, largura: 16 } => "uint16_t".into(),
            TipoIr::Inteiro { sinalizado: false, largura: 32 } => "uint32_t".into(),
            TipoIr::Inteiro { sinalizado: false, largura: 64 } => "uint64_t".into(),
            TipoIr::Decimal { largura: 32 } => "float".into(),
            TipoIr::Decimal { largura: 64 } => "double".into(),
            TipoIr::Booleano => "bool".into(),
            TipoIr::Caractere => "uint32_t".into(),
            TipoIr::Texto => "char *".into(),
            TipoIr::Vazio => "void".into(),
            TipoIr::Nulo => "void *".into(),
            TipoIr::Lista(_) => "NebulaLista".into(),
            TipoIr::Nomeado(nome) => Self::identificador(nome),
            TipoIr::Desconhecido => return Err(ErroBackend {
                codigo: "CGN001",
                mensagem: "O backend recebeu um tipo desconhecido.".into(),
            }),
            _ => return Err(ErroBackend {
                codigo: "CGN002",
                mensagem: format!("Tipo ainda nao suportado pelo backend: {tipo:?}."),
            }),
        };
        Ok(resultado)
    }

    fn tipo_elemento(tipo: &TipoIr) -> Result<&TipoIr, ErroBackend> {
        if let TipoIr::Lista(elemento) = tipo { Ok(elemento) } else {
            Err(ErroBackend { codigo: "CGN003", mensagem: "Operacao exige um tipo lista.".into() })
        }
    }

    fn literal_texto(valor: &str) -> String {
        let mut saida = String::from("\"");
        for c in valor.chars() {
            match c {
                '\\' => saida.push_str("\\\\"),
                '"' => saida.push_str("\\\""),
                '\n' => saida.push_str("\\n"),
                '\r' => saida.push_str("\\r"),
                '\t' => saida.push_str("\\t"),
                '\0' => saida.push_str("\\000"),
                c if c.is_control() => { let _ = write!(saida, "\\{:03o}", c as u32); },
                c => saida.push(c),
            }
        }
        saida.push('"');
        saida
    }

    fn operador_binario(operador: &str) -> Result<&'static str, ErroBackend> {
        match operador {
            "Soma" => Ok("+"),
            "Subtracao" => Ok("-"),
            "Multiplicacao" => Ok("*"),
            "Divisao" => Ok("/"),
            "Modulo" => Ok("%"),
            "Igual" => Ok("=="),
            "Diferente" => Ok("!="),
            "Menor" => Ok("<"),
            "Maior" => Ok(">"),
            "MenorOuIgual" => Ok("<="),
            "MaiorOuIgual" => Ok(">="),
            "E" => Ok("&&"),
            "Ou" => Ok("||"),
            _ => Err(ErroBackend { codigo: "CGN004", mensagem: format!("Operador binario desconhecido: {operador}.") }),
        }
    }

    fn operador_unario(operador: &str) -> Result<&'static str, ErroBackend> {
        match operador {
            "Nao" => Ok("!"),
            "Negativo" => Ok("-"),
            "Positivo" => Ok("+"),
            _ => Err(ErroBackend { codigo: "CGN005", mensagem: format!("Operador unario desconhecido: {operador}.") }),
        }
    }

    fn expressao(&mut self, expressao: &ExpressaoIr) -> Result<String, ErroBackend> {
        let valor = match &expressao.valor {
            ExpressaoIrTipo::Constante(c) => match c {
                ConstanteIr::Inteiro(v) => v.to_string(),
                ConstanteIr::Decimal(v) if v.is_finite() => format!("{v:.17}"),
                ConstanteIr::Decimal(_) => return Err(ErroBackend { codigo: "CGN006", mensagem: "Literal decimal nao finito.".into() }),
                ConstanteIr::Texto(v) => Self::literal_texto(v),
                ConstanteIr::Caractere(v) => format!("UINT32_C({})", *v as u32),
                ConstanteIr::Booleano(v) => if *v { "true".into() } else { "false".into() },
                ConstanteIr::Nulo => "NULL".into(),
            },
            ExpressaoIrTipo::Variavel(nome) => Self::identificador(nome),
            ExpressaoIrTipo::Unaria { operador, operando } => {
                format!("({}{})", Self::operador_unario(operador)?, self.expressao(operando)?)
            }
            ExpressaoIrTipo::Binaria { esquerda, operador, direita } => {
                let a = self.expressao(esquerda)?;
                let b = self.expressao(direita)?;
                if matches!(&expressao.tipo, TipoIr::Lista(_)) && operador == "Soma" {
                    format!("nebula_lista_concat({a}, {b})")
                } else if matches!(&esquerda.tipo, TipoIr::Texto) && matches!(&direita.tipo, TipoIr::Texto) {
                    match operador.as_str() {
                        "Soma" => format!("nebula_texto_concat({a}, {b})"),
                        "Igual" => format!("(strcmp({a}, {b}) == 0)"),
                        "Diferente" => format!("(strcmp({a}, {b}) != 0)"),
                        _ => format!("(({a}) {} ({b}))", Self::operador_binario(operador)?),
                    }
                } else {
                    format!("(({a}) {} ({b}))", Self::operador_binario(operador)?)
                }
            }
            ExpressaoIrTipo::Chamada { nome, argumentos } => {
                let mut valores = Vec::new();
                for argumento in argumentos { valores.push(self.expressao(argumento)?); }
                let nome_curto = nome.rsplit('.').next().unwrap_or(nome);
                if nome.split('.').any(|parte| parte == "runtime_texto") && nome_curto == "converter_d64" {
                    let tipo = Self::tipo(&expressao.tipo)?;
                    let argumento = valores.first().map(String::as_str).unwrap_or("\"\"");
                    format!("(({}){{ .nb_ok = nebula_converter_d64_ok({}), .nb_valor = nebula_converter_d64({}), .nb_finito = nebula_converter_d64_finito({}) }})", tipo, argumento, argumento, argumento)
                } else if nome.split('.').any(|parte| parte == "runtime_texto") && nome_curto == "converter_i128" {
                    let tipo = Self::tipo(&expressao.tipo)?;
                    let argumento = valores.first().map(String::as_str).unwrap_or("\"\"");
                    format!("(({}){{ .nb_ok = nebula_converter_i128_ok({}), .nb_valor = nebula_converter_i128_valor({}) }})", tipo, argumento, argumento)
                } else if nome.split('.').any(|parte| parte == "runtime_texto") && nome_curto == "operar_i128" {
                    let tipo = Self::tipo(&expressao.tipo)?;
                    let a = valores.first().map(String::as_str).unwrap_or("\"\"");
                    let op = valores.get(1).map(String::as_str).unwrap_or("\"\"");
                    let b = valores.get(2).map(String::as_str).unwrap_or("\"\"");
                    format!("(({}){{ .nb_ok = nebula_operar_i128_ok({}, {}, {}), .nb_valor = nebula_operar_i128_valor({}, {}, {}) }})", tipo, a, op, b, a, op, b)
                } else if nome_curto == "backend_saida_anexar" {
                    format!("nebula_texto_anexar({})", valores.join(", "))
                } else if nome_curto.starts_with("codegen_lista_truncar_") {
                    format!("nebula_lista_truncar({})", valores.join(", "))
                } else if nome_curto.starts_with("anexar_lista_") || matches!(nome_curto, "lexer_tokens_anexar" | "semantica_simbolos_anexar") {
                    format!("nebula_lista_anexar({})", valores.join(", "))
                } else {
                    let nativo = if nome.split('.').any(|parte| parte == "runtime_texto") {
                        match nome_curto {
                            "arquivo_existe" => Some("nebula_arquivo_existe"),
                            "diretorio_de" => Some("nebula_diretorio_de"),
                            "juntar_caminho" => Some("nebula_juntar_caminho"),
                            "caminho_canonico" => Some("nebula_caminho_canonico"),
                            "caminho_dentro_de" => Some("nebula_caminho_dentro_de"),
                            "tamanho_texto" => Some("nebula_texto_tamanho"),
                            "tamanho_bytes_texto" => Some("nebula_texto_tamanho_bytes"),
                            "caractere_em_byte" => Some("nebula_texto_caractere_byte"),
                            "caracteres_texto" => Some("nebula_caracteres_texto"),
                            "tamanho_lista_car" => Some("nebula_tamanho_lista_car"),
                            "tamanho_bytes_car" => Some("nebula_tamanho_bytes_car"),
                            "arquivo_anexar_texto" => Some("nebula_arquivo_anexar_texto"),
                            "texto_anexar_linha_mutavel" => Some("nebula_texto_anexar_linha_mutavel"),
                            "texto_liberar_mutavel" => Some("nebula_texto_liberar_mutavel"),
                            "eh_espaco" => Some("nebula_eh_espaco"),
                            "eh_alfabetico" => Some("nebula_eh_alfabetico"),
                            "eh_digito_ascii" => Some("nebula_eh_digito_ascii"),
                            "car_para_texto" => Some("nebula_car_para_texto"),
                            "juntar_caracteres" => Some("nebula_juntar_caracteres"),
                            "comeca_com" => Some("nebula_comeca_com"),
                            "remover_prefixo" => Some("nebula_remover_prefixo"),
                            "contem_texto" => Some("nebula_contem_texto"),
                            "substituir_texto" => Some("nebula_substituir_texto"),
                            "texto_de_d64" => Some("nebula_texto_de_d64"),
                            "comparar_i128" => Some("nebula_comparar_i128"),
                            _ => None,
                        }
                    } else {
                        None
                    };
                    format!("{}({})", nativo.unwrap_or(&Self::identificador(nome)), valores.join(", "))
                }
            }
            ExpressaoIrTipo::AcessoCampo { objeto, campo } => {
                if let ExpressaoIrTipo::Variavel(nome) = &objeto.valor {
                    if self.enums.contains(nome) {
                        format!("{}_{}", Self::identificador(nome), Self::identificador(campo).trim_start_matches("nb_"))
                    } else {
                        format!("({}).{}", self.expressao(objeto)?, Self::identificador(campo))
                    }
                } else {
                    format!("({}).{}", self.expressao(objeto)?, Self::identificador(campo))
                }
            }
            ExpressaoIrTipo::AcessoIndice { objeto, indice } => {
                let obj = self.expressao(objeto)?;
                let idx = self.expressao(indice)?;
                if matches!(&objeto.tipo, TipoIr::Texto) {
                    format!("nebula_texto_indice({obj}, (size_t)({idx}))")
                } else {
                    let elemento = Self::tipo_elemento(&objeto.tipo)?;
                    let tipo = Self::tipo(elemento)?;
                    format!("((({tipo} *)({obj}).dados)[{idx}])")
                }
            }
            ExpressaoIrTipo::Lista(valores) => {
                let elemento = Self::tipo_elemento(&expressao.tipo)?;
                let tipo = Self::tipo(elemento)?;
                if valores.is_empty() {
                    "((NebulaLista){ .dados = NULL, .tamanho = 0, .tamanho_elemento = sizeof(".to_owned() + &tipo + ") })"
                } else {
                    let mut itens = Vec::new();
                    for item in valores { itens.push(self.expressao(item)?); }
                    let dados = format!("((const {tipo}[]){{ {} }})", itens.join(", "));
                    format!("nebula_lista_criar(sizeof({tipo}), {}, {dados})", itens.len())
                }
            }
            ExpressaoIrTipo::Estrutura { nome, campos } => {
                let mut itens = Vec::new();
                for (campo, valor) in campos {
                    itens.push(format!(".{} = {}", Self::identificador(campo), self.expressao(valor)?));
                }
                format!("({}){{ {} }}", Self::identificador(nome), itens.join(", "))
            }
            ExpressaoIrTipo::LerArquivo(caminho) => format!("nebula_ler_arquivo({})", self.expressao(caminho)?),
            ExpressaoIrTipo::ArgumentosCli => "nebula_argumentos_cli()".into(),
        };
        Ok(valor)
    }

    fn emitir_runtime(&mut self) {
        self.saida.push_str(r#"#define _XOPEN_SOURCE 700
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <inttypes.h>
#include <unistd.h>
#include <limits.h>
#include <wctype.h>
#include <math.h>

typedef struct {
    void *dados;
    size_t tamanho;
    size_t tamanho_elemento;
    size_t capacidade;
} NebulaLista;

static int nebula_argc;
static char **nebula_argv;

static NebulaLista nebula_lista_criar(size_t tamanho_elemento, size_t tamanho, const void *dados) {
    NebulaLista lista = { NULL, tamanho, tamanho_elemento, tamanho };
    if (tamanho == 0) return lista;
    lista.dados = malloc(tamanho_elemento * tamanho);
    if (lista.dados == NULL) { fprintf(stderr, "Nebula: falha lista_criar (elemento=%zu, itens=%zu)\n", tamanho_elemento, tamanho); exit(70); }
    memcpy(lista.dados, dados, tamanho_elemento * tamanho);
    return lista;
}
static NebulaLista nebula_lista_concat(NebulaLista a, NebulaLista b) {
    if (a.tamanho_elemento != b.tamanho_elemento || a.tamanho > SIZE_MAX - b.tamanho) {
        fputs("Nebula: listas incompativeis ou grandes demais\\n", stderr);
        exit(70);
    }
    size_t tamanho = a.tamanho + b.tamanho;
    if (a.tamanho_elemento != 0 && tamanho > SIZE_MAX / a.tamanho_elemento) {
        fputs("Nebula: lista grande demais\\n", stderr);
        exit(70);
    }
    NebulaLista resultado = { NULL, tamanho, a.tamanho_elemento, tamanho };
    if (tamanho == 0 || a.tamanho_elemento == 0) return resultado;
    resultado.dados = malloc(tamanho * a.tamanho_elemento);
    if (!resultado.dados) { fprintf(stderr, "Nebula: falha lista_concat (elemento=%zu, itens=%zu)\\n", a.tamanho_elemento, tamanho); exit(70); }
    if (a.tamanho) memcpy(resultado.dados, a.dados, a.tamanho * a.tamanho_elemento);
    if (b.tamanho) memcpy((char *)resultado.dados + a.tamanho * a.tamanho_elemento, b.dados, b.tamanho * b.tamanho_elemento);
    return resultado;
}
static NebulaLista nebula_lista_truncar(NebulaLista a, size_t n) {
    if (n > a.tamanho) {
        fputs("Nebula: truncamento de lista invalido\\n", stderr);
        exit(70);
    }
    a.tamanho = n;
    return a;
}
static NebulaLista nebula_lista_anexar(NebulaLista a, NebulaLista b) {
    size_t tamanho_elemento = a.tamanho_elemento != 0 ? a.tamanho_elemento : b.tamanho_elemento;
    if (tamanho_elemento == 0 && a.tamanho + b.tamanho != 0) {
        fputs("Nebula: tamanho de elemento invalido\\n", stderr);
        exit(70);
    }
    if ((a.tamanho_elemento != 0 && a.tamanho_elemento != tamanho_elemento) ||
        (b.tamanho_elemento != 0 && b.tamanho_elemento != tamanho_elemento)) {
        fputs("Nebula: listas incompativeis\\n", stderr);
        exit(70);
    }
    if (a.tamanho > SIZE_MAX - b.tamanho) {
        fputs("Nebula: lista grande demais\\n", stderr);
        exit(70);
    }
    size_t tamanho = a.tamanho + b.tamanho;
    if (tamanho_elemento != 0 && tamanho > SIZE_MAX / tamanho_elemento) {
        fputs("Nebula: lista grande demais\\n", stderr);
        exit(70);
    }
    bool alias = a.dados != NULL && b.dados == a.dados;
    size_t bytes_b = b.tamanho * tamanho_elemento;
    void *copia_b = NULL;
    if (alias && bytes_b != 0) {
        copia_b = malloc(bytes_b);
        if (copia_b == NULL) {
            fputs("Nebula: memoria insuficiente\\n", stderr);
            exit(70);
        }
        memcpy(copia_b, b.dados, bytes_b);
    }
    size_t capacidade = a.capacidade;
    if (capacidade < a.tamanho) capacidade = a.tamanho;
    if (capacidade == 0 && tamanho != 0) capacidade = 4;
    while (capacidade < tamanho) {
        if (capacidade > SIZE_MAX / 2) {
            capacidade = tamanho;
            break;
        }
        capacidade *= 2;
    }
    if (tamanho_elemento != 0 && capacidade > SIZE_MAX / tamanho_elemento) {
        capacidade = tamanho;
    }
    void *dados = realloc(a.dados, capacidade * tamanho_elemento);
    if (dados == NULL && tamanho != 0) {
        free(copia_b);
        fprintf(stderr, "Nebula: memoria insuficiente ao anexar lista (itens=%zu, bytes_por_item=%zu, capacidade=%zu)\\n", tamanho, tamanho_elemento, capacidade);
        exit(70);
    }
    a.dados = dados;
    a.tamanho_elemento = tamanho_elemento;
    a.capacidade = capacidade;
    if (b.tamanho != 0) {
        const void *origem = alias ? copia_b : b.dados;
        memcpy((char *)a.dados + (a.tamanho * tamanho_elemento), origem, bytes_b);
    }
    if (alias) {
        free(copia_b);
    } else if (b.dados != NULL) {
        free(b.dados);
    }
    a.tamanho = tamanho;
    return a;
}

static char *nebula_ler_arquivo(const char *caminho) {
    FILE *arquivo = fopen(caminho, "rb");
    if (arquivo == NULL) { perror(caminho); exit(66); }
    if (fseek(arquivo, 0, SEEK_END) != 0) { perror(caminho); exit(74); }
    long tamanho = ftell(arquivo);
    if (tamanho < 0) { perror(caminho); exit(74); }
    rewind(arquivo);
    char *texto = malloc((size_t)tamanho + 1);
    if (texto == NULL) { fputs("Nebula: memoria insuficiente\n", stderr); exit(70); }
    size_t lido = fread(texto, 1, (size_t)tamanho, arquivo);
    if (lido != (size_t)tamanho || ferror(arquivo)) { perror(caminho); exit(74); }
    texto[lido] = '\0';
    fclose(arquivo);
    return texto;
}

static void nebula_escrever_arquivo(const char *caminho, const char *conteudo) {
    FILE *arquivo = fopen(caminho, "wb");
    if (arquivo == NULL) { perror(caminho); exit(73); }
    size_t tamanho = strlen(conteudo);
    if (fwrite(conteudo, 1, tamanho, arquivo) != tamanho) { perror(caminho); exit(74); }
    if (fclose(arquivo) != 0) { perror(caminho); exit(74); }
}

static bool nebula_arquivo_anexar_texto(const char *caminho, const char *conteudo) {
    FILE *arquivo = fopen(caminho, "ab");
    if (arquivo == NULL) return false;
    size_t tamanho = strlen(conteudo);
    bool sucesso = fwrite(conteudo, 1, tamanho, arquivo) == tamanho;
    if (fclose(arquivo) != 0) sucesso = false;
    return sucesso;
}

static char *nebula_texto_anexar_linha_mutavel(char *base, uint64_t nivel, const char *conteudo) {
    const char *atual = base == NULL ? "" : base;
    size_t tamanho_base = strlen(atual);
    size_t tamanho_conteudo = strlen(conteudo);
    if (nivel > (SIZE_MAX - tamanho_base - tamanho_conteudo - 2) / 4) {
        fputs("Nebula: texto grande demais\\n", stderr);
        exit(70);
    }
    size_t indentacao = (size_t)nivel * 4;
    size_t total = tamanho_base + indentacao + tamanho_conteudo + 1;
    char *resultado = (base == NULL || base[0] == '\\0')
        ? malloc(total + 1)
        : realloc(base, total + 1);
    if (resultado == NULL) {
        fputs("Nebula: memoria insuficiente\\n", stderr);
        exit(70);
    }
    memset(resultado + tamanho_base, ' ', indentacao);
    memcpy(resultado + tamanho_base + indentacao, conteudo, tamanho_conteudo);
    resultado[total - 1] = '\\n';
    resultado[total] = '\\0';
    return resultado;
}

static void nebula_texto_liberar_mutavel(char *valor) {
    if (valor != NULL && valor[0] != '\\0') free(valor);
}

static NebulaLista nebula_argumentos_cli(void) {
    size_t quantidade = nebula_argc > 1 ? (size_t)(nebula_argc - 1) : 0;
    return nebula_lista_criar(sizeof(char *), quantidade, quantidade ? (const void *)&nebula_argv[1] : NULL);
}

static char *nebula_texto_concat(const char *a, const char *b) {
    size_t tamanho_a = strlen(a), tamanho_b = strlen(b);
    char *resultado = malloc(tamanho_a + tamanho_b + 1);
    if (resultado == NULL) { fprintf(stderr, "Nebula: falha texto_concat (bytes_a=%zu, bytes_b=%zu)\n", tamanho_a, tamanho_b); exit(70); }
    memcpy(resultado, a, tamanho_a);
    memcpy(resultado + tamanho_a, b, tamanho_b + 1);
    return resultado;
}

static char *nebula_texto_anexar(char *a, char *b) {
    if (a == NULL) a = "";
    if (b == NULL) b = "";
    size_t tamanho_a = strlen(a), tamanho_b = strlen(b);
    if (tamanho_b > SIZE_MAX - tamanho_a - 1) {
        fputs("Nebula: texto grande demais\\n", stderr);
        exit(70);
    }
    char *resultado = realloc(a, tamanho_a + tamanho_b + 1);
    if (resultado == NULL) {
        fprintf(stderr, "Nebula: falha texto_anexar (bytes_a=%zu, bytes_b=%zu)\\n", tamanho_a, tamanho_b);
        exit(70);
    }
    memcpy(resultado + tamanho_a, b, tamanho_b + 1);
    free(b);
    return resultado;
}

static uint32_t nebula_texto_indice(const char *texto, size_t indice) {
    const unsigned char *p = (const unsigned char *)texto;
    while (*p != 0 && indice > 0) {
        if ((*p & 0xc0) != 0x80) --indice;
        ++p;
    }
    if (*p == 0) return 0;
    if (*p < 0x80) return *p;
    if ((*p & 0xe0) == 0xc0) return ((uint32_t)(p[0] & 0x1f) << 6) | (uint32_t)(p[1] & 0x3f);
    if ((*p & 0xf0) == 0xe0) return ((uint32_t)(p[0] & 0x0f) << 12) | ((uint32_t)(p[1] & 0x3f) << 6) | (uint32_t)(p[2] & 0x3f);
    return ((uint32_t)(p[0] & 0x07) << 18) | ((uint32_t)(p[1] & 0x3f) << 12) | ((uint32_t)(p[2] & 0x3f) << 6) | (uint32_t)(p[3] & 0x3f);
}

static size_t nebula_texto_tamanho(const char *texto) {
    size_t total = 0;
    for (const unsigned char *p = (const unsigned char *)texto; *p != 0; ++p) {
        if ((*p & 0xc0) != 0x80) ++total;
    }
    return total;
}

static size_t nebula_texto_tamanho_bytes(const char *texto) {
    return texto == NULL ? 0 : strlen(texto);
}

static uint32_t nebula_texto_caractere_byte(const char *texto, size_t indice) {
    if (texto == NULL) return 0;
    size_t tamanho = strlen(texto);
    if (indice >= tamanho) return 0;
    const unsigned char *p = (const unsigned char *)texto + indice;
    if (*p < 0x80) return *p;
    if ((*p & 0xe0) == 0xc0 && indice + 1 < tamanho) {
        return ((uint32_t)(p[0] & 0x1f) << 6) | (uint32_t)(p[1] & 0x3f);
    }
    if ((*p & 0xf0) == 0xe0 && indice + 2 < tamanho) {
        return ((uint32_t)(p[0] & 0x0f) << 12) | ((uint32_t)(p[1] & 0x3f) << 6) | (uint32_t)(p[2] & 0x3f);
    }
    if ((*p & 0xf8) == 0xf0 && indice + 3 < tamanho) {
        return ((uint32_t)(p[0] & 0x07) << 18) | ((uint32_t)(p[1] & 0x3f) << 12) | ((uint32_t)(p[2] & 0x3f) << 6) | (uint32_t)(p[3] & 0x3f);
    }
    return 0;
}

static void nebula_exibir_texto(const char *valor) { puts(valor == NULL ? "nulo" : valor); }
static void nebula_exibir_booleano(bool valor) { puts(valor ? "verdadeiro" : "falso"); }
static void nebula_imprimir_caractere(uint32_t valor) {
    if (valor <= 0x7f) putchar((int)valor);
    else if (valor <= 0x7ff) { putchar((int)(0xc0 | (valor >> 6))); putchar((int)(0x80 | (valor & 0x3f))); }
    else if (valor <= 0xffff) { putchar((int)(0xe0 | (valor >> 12))); putchar((int)(0x80 | ((valor >> 6) & 0x3f))); putchar((int)(0x80 | (valor & 0x3f))); }
    else { putchar((int)(0xf0 | (valor >> 18))); putchar((int)(0x80 | ((valor >> 12) & 0x3f))); putchar((int)(0x80 | ((valor >> 6) & 0x3f))); putchar((int)(0x80 | (valor & 0x3f))); }
}

static char *nebula_car_para_texto(uint32_t valor) {
    char *texto = malloc(5);
    if (!texto) { fputs("Nebula: memoria insuficiente\n", stderr); exit(70); }
    size_t tamanho = 0;
    if (valor <= 0x7f) texto[tamanho++] = (char)valor;
    else if (valor <= 0x7ff) { texto[tamanho++] = (char)(0xc0 | (valor >> 6)); texto[tamanho++] = (char)(0x80 | (valor & 0x3f)); }
    else if (valor <= 0xffff) { texto[tamanho++] = (char)(0xe0 | (valor >> 12)); texto[tamanho++] = (char)(0x80 | ((valor >> 6) & 0x3f)); texto[tamanho++] = (char)(0x80 | (valor & 0x3f)); }
    else { texto[tamanho++] = (char)(0xf0 | (valor >> 18)); texto[tamanho++] = (char)(0x80 | ((valor >> 12) & 0x3f)); texto[tamanho++] = (char)(0x80 | ((valor >> 6) & 0x3f)); texto[tamanho++] = (char)(0x80 | (valor & 0x3f)); }
    texto[tamanho] = '\0';
    return texto;
}
static NebulaLista nebula_caracteres_texto(const char *texto) {
    size_t tamanho = nebula_texto_tamanho(texto);
    uint32_t *dados = tamanho ? malloc(tamanho * sizeof(uint32_t)) : NULL;
    if (tamanho && !dados) { fprintf(stderr, "Nebula: falha caracteres_texto (caracteres=%zu)\n", tamanho); exit(70); }
    for (size_t i = 0; i < tamanho; ++i) dados[i] = nebula_texto_indice(texto, i);
    NebulaLista resultado = { dados, tamanho, sizeof(uint32_t), tamanho };
    return resultado;
}
static size_t nebula_tamanho_lista_car(NebulaLista valores) { return valores.tamanho; }
static size_t nebula_tamanho_bytes_car(uint32_t valor) { return valor <= 0x7f ? 1 : valor <= 0x7ff ? 2 : valor <= 0xffff ? 3 : 4; }
static bool nebula_eh_espaco(uint32_t valor) { return iswspace((wint_t)valor) != 0; }
static bool nebula_eh_alfabetico(uint32_t valor) { return iswalpha((wint_t)valor) != 0; }
static bool nebula_eh_digito_ascii(uint32_t valor) { return valor >= '0' && valor <= '9'; }
static char *nebula_juntar_caracteres(NebulaLista valores) {
    uint32_t *itens = (uint32_t *)valores.dados;
    size_t capacidade = valores.tamanho * 4 + 1;
    char *resultado = malloc(capacidade);
    if (!resultado) { fprintf(stderr, "Nebula: falha juntar_caracteres (caracteres=%zu)\n", valores.tamanho); exit(70); }
    size_t posicao = 0;
    for (size_t i = 0; i < valores.tamanho; ++i) {
        char *parte = nebula_car_para_texto(itens[i]);
        size_t tamanho = strlen(parte);
        memcpy(resultado + posicao, parte, tamanho);
        posicao += tamanho;
        free(parte);
    }
    resultado[posicao] = '\0';
    return resultado;
}
static bool nebula_comeca_com(const char *valor, const char *prefixo) {
    size_t tamanho = strlen(prefixo);
    return strncmp(valor, prefixo, tamanho) == 0;
}
static char *nebula_remover_prefixo(const char *valor, const char *prefixo) {
    return strdup(nebula_comeca_com(valor, prefixo) ? valor + strlen(prefixo) : valor);
}
static bool nebula_contem_texto(const char *valor, const char *procurado) { return strstr(valor, procurado) != NULL; }
static char *nebula_substituir_texto(const char *valor, const char *origem, const char *destino) {
    if (!valor || !origem || !*origem) return strdup(valor ? valor : "");
    size_t n_origem = strlen(origem), n_destino = strlen(destino), ocorrencias = 0;
    for (const char *p = valor; (p = strstr(p, origem)) != NULL; p += n_origem) ++ocorrencias;
    size_t tamanho_original = strlen(valor);
    size_t tamanho;
    if (n_destino >= n_origem) {
        size_t aumento = n_destino - n_origem;
        if (aumento != 0 && ocorrencias > (SIZE_MAX - tamanho_original - 1) / aumento) {
            fputs("Nebula: texto grande demais\n", stderr);
            exit(70);
        }
        tamanho = tamanho_original + ocorrencias * aumento + 1;
    } else {
        tamanho = tamanho_original - ocorrencias * (n_origem - n_destino) + 1;
    }
    char *resultado = malloc(tamanho);
    if (!resultado) { fputs("Nebula: memoria insuficiente\n", stderr); exit(70); }
    const char *p = valor;
    char *saida = resultado;
    while (true) {
        const char *achado = strstr(p, origem);
        if (!achado) { strcpy(saida, p); break; }
        size_t trecho = (size_t)(achado - p);
        memcpy(saida, p, trecho);
        saida += trecho;
        memcpy(saida, destino, n_destino);
        saida += n_destino;
        p = achado + n_origem;
    }
    return resultado;
}
static bool nebula_arquivo_existe(const char *caminho) { return caminho && access(caminho, F_OK) == 0; }
static char *nebula_diretorio_de(const char *caminho) {
    if (!caminho || !*caminho) return strdup(".");
    char *resultado = strdup(caminho);
    if (!resultado) return NULL;
    char *separador = strrchr(resultado, '/');
    if (!separador) { free(resultado); return strdup("."); }
    if (separador == resultado) separador[1] = '\0';
    else *separador = '\0';
    return resultado;
}
static char *nebula_juntar_caminho(const char *diretorio, const char *parte) {
    if (!diretorio || !*diretorio) return strdup(parte ? parte : "");
    if (!parte || !*parte) return strdup(diretorio);
    size_t a = strlen(diretorio), b = strlen(parte);
    bool barra = diretorio[a - 1] == '/';
    char *resultado = malloc(a + b + (barra ? 1 : 2));
    if (!resultado) return NULL;
    memcpy(resultado, diretorio, a);
    if (!barra) resultado[a++] = '/';
    memcpy(resultado + a, parte, b + 1);
    return resultado;
}
static char *nebula_caminho_canonico(const char *caminho) {
    if (!caminho) return strdup("");
    char buffer[PATH_MAX];
    if (!realpath(caminho, buffer)) return strdup("");
    return strdup(buffer);
}
static bool nebula_caminho_dentro_de(const char *raiz, const char *caminho) {
    char *base = nebula_caminho_canonico(raiz);
    char *alvo = nebula_caminho_canonico(caminho);
    if (!base || !alvo) { free(base); free(alvo); return false; }
    size_t tamanho = strlen(base);
    bool valido = strncmp(base, alvo, tamanho) == 0
        && (alvo[tamanho] == '\0' || (tamanho > 0 && base[tamanho - 1] == '/') || alvo[tamanho] == '/');
    free(base);
    free(alvo);
    return valido;
}
static char *nebula_texto_de_d64(double valor) {
    char buffer[64];
    snprintf(buffer, sizeof(buffer), "%.17g", valor);
    return strdup(buffer);
}
static bool nebula_converter_d64_ok(const char *valor) { if (!valor) return false; char *fim = NULL; strtod(valor, &fim); return fim != valor && *fim == '\0'; }
static bool nebula_converter_d64_finito(const char *valor) { return valor && isfinite(strtod(valor, NULL)); }
static double nebula_converter_d64(const char *valor) { return strtod(valor, NULL); }
static bool nebula_i128_parse(const char *s, __int128 *out) {
    if (!s || !*s) return false;
    bool neg = false;
    size_t i = 0;
    if (s[i] == '-' || s[i] == '+') { neg = s[i] == '-'; ++i; }
    if (!s[i]) return false;
    unsigned __int128 limite = neg ? (((unsigned __int128)1) << 127) : ((((unsigned __int128)1) << 127) - 1);
    unsigned __int128 n = 0;
    for (; s[i]; ++i) {
        if (s[i] < '0' || s[i] > '9') return false;
        unsigned d = (unsigned)(s[i] - '0');
        if (n > (limite - d) / 10) return false;
        n = n * 10 + d;
    }
    if (neg) {
        if (n == (((unsigned __int128)1) << 127)) *out = -((__int128)(n - 1)) - 1;
        else *out = -(__int128)n;
    } else *out = (__int128)n;
    return true;
}
static char *nebula_i128_text(__int128 v) {
    char b[48];
    size_t p = sizeof(b);
    b[--p] = '\0';
    bool neg = v < 0;
    unsigned __int128 n = neg ? (unsigned __int128)(-(v + 1)) + 1 : (unsigned __int128)v;
    do { b[--p] = (char)('0' + n % 10); n /= 10; } while (n);
    if (neg) b[--p] = '-';
    return strdup(b + p);
}
static bool nebula_converter_i128_ok(const char *s) { __int128 v; return nebula_i128_parse(s, &v); }
static char *nebula_converter_i128_valor(const char *s) {
    __int128 v;
    if (!nebula_i128_parse(s, &v)) return strdup("");
    return nebula_i128_text(v);
}
static bool nebula_operar_i128_calcular(const char *a, const char *op, const char *b, __int128 *r) {
    __int128 x, y;
    if (!nebula_i128_parse(a, &x) || !nebula_i128_parse(b, &y)) return false;
    if (strcmp(op, "+") == 0) return !__builtin_add_overflow(x, y, r);
    if (strcmp(op, "-") == 0) return !__builtin_sub_overflow(x, y, r);
    if (strcmp(op, "*") == 0) return !__builtin_mul_overflow(x, y, r);
    if (strcmp(op, "/") == 0) {
        if (y == 0 || (x == -((__int128)((((unsigned __int128)1) << 127) - 1)) - 1 && y == -1)) return false;
        *r = x / y;
        return true;
    }
    if (strcmp(op, "%") == 0) { if (y == 0) return false; *r = x % y; return true; }
    return false;
}
static bool nebula_operar_i128_ok(const char *a, const char *op, const char *b) {
    __int128 r;
    return nebula_operar_i128_calcular(a, op, b, &r);
}
static char *nebula_operar_i128_valor(const char *a, const char *op, const char *b) {
    __int128 r;
    if (!nebula_operar_i128_calcular(a, op, b, &r)) return strdup("");
    return nebula_i128_text(r);
}
static bool nebula_comparar_i128(const char *a, const char *op, const char *b) {
    __int128 x, y;
    if (!nebula_i128_parse(a, &x) || !nebula_i128_parse(b, &y)) return false;
    if (strcmp(op, "==") == 0) return x == y;
    if (strcmp(op, "!=") == 0) return x != y;
    if (strcmp(op, "<") == 0) return x < y;
    if (strcmp(op, ">") == 0) return x > y;
    if (strcmp(op, "<=") == 0) return x <= y;
    if (strcmp(op, ">=") == 0) return x >= y;
    return false;
}

"#);
    }

    fn emitir_tipo_declaracoes(&mut self) -> Result<(), ErroBackend> {
        let declaracoes = self.programa.declaracoes.clone();
        let estruturas: Vec<_> = declaracoes.iter().filter_map(|declaracao| {
            if let DeclaracaoIr::Estrutura { nome, campos, .. } = declaracao {
                Some((nome.clone(), campos.clone()))
            } else {
                None
            }
        }).collect();
        let nomes_estruturas: HashSet<String> =
            estruturas.iter().map(|(nome, _)| nome.clone()).collect();

        for (nome, _) in &estruturas {
            self.linha(format!("typedef struct {} {};", Self::identificador(nome), Self::identificador(nome)));
        }

        for declaracao in &declaracoes {
            if let DeclaracaoIr::Enumeracao { nome, variantes, .. } = declaracao {
                self.linha(format!("typedef enum {} {{", Self::identificador(nome)));
                self.nivel += 1;
                for (indice, variante) in variantes.iter().enumerate() {
                    self.linha(format!("{}_{} = {},", Self::identificador(nome), Self::identificador(variante).trim_start_matches("nb_"), indice));
                }
                self.nivel -= 1;
                self.linha(format!("}} {};", Self::identificador(nome)));
            }
        }

        let mut emitidas = HashSet::new();
        while emitidas.len() < estruturas.len() {
            let proxima = estruturas.iter().find(|(nome, campos)| {
                !emitidas.contains(nome)
                    && campos.iter().all(|campo| match &campo.tipo {
                        TipoIr::Nomeado(dependencia) if nomes_estruturas.contains(dependencia) => {
                            emitidas.contains(dependencia)
                        }
                        _ => true,
                    })
            });
            let Some((nome, campos)) = proxima else {
                return Err(ErroBackend {
                    codigo: "CGN018",
                    mensagem: "Dependencia circular entre estruturas por valor.".into(),
                });
            };

            self.linha(format!("struct {} {{", Self::identificador(nome)));
            self.nivel += 1;
            for campo in campos {
                self.linha(format!("{} {};", Self::tipo(&campo.tipo)?, Self::identificador(&campo.nome)));
            }
            self.nivel -= 1;
            self.linha("};");
            emitidas.insert(nome.clone());
        }
        Ok(())
    }

    fn emitir_globais(&mut self) -> Result<(), ErroBackend> {
        let declaracoes = self.programa.declaracoes.clone();
        for declaracao in &declaracoes {
            if let DeclaracaoIr::VariavelGlobal { nome, tipo, .. } = declaracao {
                self.linha(format!("static {} {};", Self::tipo(tipo)?, Self::identificador(nome)));
            }
        }
        self.linha("static void nebula_inicializar_globais(void) {");
        self.nivel += 1;
        for declaracao in &declaracoes {
            if let DeclaracaoIr::VariavelGlobal { nome, valor, .. } = declaracao {
                let nome = Self::identificador(nome);
                let valor = self.expressao(valor)?;
                self.linha(format!("{nome} = {valor};"));
            }
        }
        self.nivel -= 1;
        self.linha("}");
        Ok(())
    }

    fn assinatura(funcao: &FuncaoIr) -> Result<String, ErroBackend> {
        let retorno = Self::tipo(&funcao.retorno)?;
        let parametros = if funcao.parametros.is_empty() {
            "void".to_owned()
        } else {
            funcao.parametros.iter().map(|p| {
                Ok(format!("{} {}", Self::tipo(&p.tipo)?, Self::identificador(&p.nome)))
            }).collect::<Result<Vec<_>, ErroBackend>>()?.join(", ")
        };
        Ok(format!("{retorno} {}({parametros})", Self::identificador(&funcao.nome)))
    }

    fn emitir_prototipos(&mut self) -> Result<(), ErroBackend> {
        let funcoes = self.programa.funcoes.clone();
        for funcao in &funcoes {
            self.linha(format!("{};", Self::assinatura(funcao)?));
        }
        if !self.programa.funcoes.is_empty() { self.linha(""); }
        Ok(())
    }

    fn emitir_exibicao(&mut self, valor: &ExpressaoIr) -> Result<(), ErroBackend> {
        let expressao = self.expressao(valor)?;
        if matches!(&valor.tipo, TipoIr::Vazio) {
            self.linha(format!("{expressao};"));
            self.linha("putchar('\\n');");
            return Ok(());
        }
        let tipo = Self::tipo(&valor.tipo)?;
        let temporario = self.temporario("exibido");
        self.linha(format!("{tipo} {temporario} = {expressao};"));
        self.emitir_exibicao_tipo(&valor.tipo, &temporario)?;
        self.linha("putchar('\\n');");
        Ok(())
    }

    fn emitir_exibicao_tipo(&mut self, tipo: &TipoIr, expressao: &str) -> Result<(), ErroBackend> {
        match tipo {
            TipoIr::Texto => self.linha(format!(
                "fputs(({expressao}) == NULL ? \"nulo\" : ({expressao}), stdout);"
            )),
            TipoIr::Booleano => self.linha(format!(
                "fputs(({expressao}) ? \"verdadeiro\" : \"falso\", stdout);"
            )),
            TipoIr::Caractere => self.linha(format!("nebula_imprimir_caractere({expressao});")),
            TipoIr::Inteiro { sinalizado: true, .. } => self.linha(format!(
                "printf(\"%lld\", (long long)({expressao}));"
            )),
            TipoIr::Inteiro { sinalizado: false, .. } => self.linha(format!(
                "printf(\"%llu\", (unsigned long long)({expressao}));"
            )),
            TipoIr::Decimal { .. } => self.linha(format!(
                "printf(\"%.17g\", (double)({expressao}));"
            )),
            TipoIr::Nulo => self.linha(format!(
                "fputs(({expressao}) == NULL ? \"nulo\" : \"nao nulo\", stdout);"
            )),
            TipoIr::Lista(elemento) => {
                let tipo_elemento = Self::tipo(elemento)?;
                let temporario = self.temporario("lista_exibida");
                let indice = self.temporario("indice_exibicao");
                self.linha(format!("NebulaLista {temporario} = {expressao};"));
                self.linha("putchar('[');");
                self.linha(format!(
                    "for (size_t {indice} = 0; {indice} < {temporario}.tamanho; ++{indice}) {{"
                ));
                self.nivel += 1;
                self.linha(format!(
                    "if ({indice} != 0) fputs(\", \", stdout);"
                ));
                let item = format!(
                    "((({tipo_elemento} *){temporario}.dados)[{indice}])"
                );
                self.emitir_exibicao_tipo(elemento, &item)?;
                self.nivel -= 1;
                self.linha("}");
                self.linha("putchar(']');");
            }
            TipoIr::Nomeado(nome) => {
                if !self.tipos_exibicao.insert(nome.clone()) {
                    self.linha("fputs(\"<recursivo>\", stdout);");
                    return Ok(());
                }
                let declaracao = self.programa.declaracoes.iter().find(|declaracao| {
                    match declaracao {
                        DeclaracaoIr::Estrutura { nome: declarado, .. }
                        | DeclaracaoIr::Enumeracao { nome: declarado, .. } => declarado == nome,
                        DeclaracaoIr::VariavelGlobal { .. } => false,
                    }
                }).cloned().ok_or_else(|| ErroBackend {
                    codigo: "CGN007",
                    mensagem: format!("Tipo nomeado sem declaracao para exibicao: {nome}."),
                })?;
                match declaracao {
                    DeclaracaoIr::Enumeracao { variantes, .. } => {
                        self.linha(format!("switch ((int)({expressao})) {{"));
                        self.nivel += 1;
                        for variante in variantes {
                            let constante = format!(
                                "{}_{}",
                                Self::identificador(nome),
                                Self::identificador(&variante).trim_start_matches("nb_")
                            );
                            let exibido = Self::literal_texto(&format!("{nome}.{variante}"));
                            self.linha(format!(
                                "case {constante}: fputs({exibido}, stdout); break;"
                            ));
                        }
                        let invalido = Self::literal_texto(&format!("{nome}.<invalido>"));
                        self.linha(format!("default: fputs({invalido}, stdout); break;"));
                        self.nivel -= 1;
                        self.linha("}");
                    }
                    DeclaracaoIr::Estrutura { mut campos, .. } => {
                        campos.sort_by(|a, b| a.nome.cmp(&b.nome));
                        let inicio = Self::literal_texto(&format!("{nome}("));
                        self.linha(format!("fputs({inicio}, stdout);"));
                        for (indice, campo) in campos.iter().enumerate() {
                            if indice > 0 {
                                self.linha("fputs(\", \", stdout);");
                            }
                            let nome_campo = Self::literal_texto(&format!("{} = ", campo.nome));
                            self.linha(format!("fputs({nome_campo}, stdout);"));
                            let acesso = format!(
                                "({expressao}).{}",
                                Self::identificador(&campo.nome)
                            );
                            self.emitir_exibicao_tipo(&campo.tipo, &acesso)?;
                        }
                        self.linha("putchar(')');");
                    }
                    DeclaracaoIr::VariavelGlobal { .. } => unreachable!(),
                }
                self.tipos_exibicao.remove(nome);
            }
            TipoIr::Vazio => {}
            TipoIr::Desconhecido => {
                return Err(ErroBackend {
                    codigo: "CGN007",
                    mensagem: "Nao e possivel exibir um valor de tipo desconhecido.".into(),
                });
            }
        }
        Ok(())
    }

    fn emitir_bloco(&mut self, bloco: &BlocoIr) -> Result<(), ErroBackend> {
        self.linha("{");
        self.nivel += 1;
        for instrucao in &bloco.instrucoes { self.emitir_instrucao(instrucao)?; }
        self.nivel -= 1;
        self.linha("}");
        Ok(())
    }

    fn emitir_instrucao(&mut self, instrucao: &InstrucaoIr) -> Result<(), ErroBackend> {
        match instrucao {
            InstrucaoIr::DeclaracaoLocal { nome, tipo, valor, .. } => {
                let tipo = Self::tipo(tipo)?;
                let valor = self.expressao(valor)?;
                self.linha(format!("{tipo} {} = {valor};", Self::identificador(nome)));
            }
            InstrucaoIr::Atribuicao { alvo, valor } => {
                let alvo = self.expressao(alvo)?;
                let valor = self.expressao(valor)?;
                self.linha(format!("{alvo} = {valor};"));
            }
            InstrucaoIr::Retorno(valor) => {
                if let Some(valor) = valor {
                    let valor = self.expressao(valor)?;
                    self.linha(format!("return {valor};"));
                } else {
                    self.linha("return;");
                }
            }
            InstrucaoIr::Exibir(valor) => self.emitir_exibicao(valor)?,
            InstrucaoIr::EscreverArquivo { caminho, conteudo } => {
                let caminho = self.expressao(caminho)?;
                let conteudo = self.expressao(conteudo)?;
                self.linha(format!("nebula_escrever_arquivo({caminho}, {conteudo});"));
            }
            InstrucaoIr::Se { condicao, corpo, alternativa } => {
                let condicao = self.expressao(condicao)?;
                self.linha(format!("if ({condicao})"));
                self.emitir_bloco(corpo)?;
                if let Some(alternativa) = alternativa {
                    self.linha("else");
                    self.emitir_bloco(alternativa)?;
                }
            }
            InstrucaoIr::Enquanto { condicao, corpo } => {
                let condicao = self.expressao(condicao)?;
                self.linha(format!("while ({condicao})"));
                self.emitir_bloco(corpo)?;
            }
            InstrucaoIr::Para { variavel, tipo_variavel, iteravel, corpo } => {
                let nome_lista = self.temporario("iteravel");
                let indice = self.temporario("indice");
                let tipo = Self::tipo(tipo_variavel)?;
                let expr = self.expressao(iteravel)?;
                self.linha(format!("{{ {} {nome_lista} = {expr};", if matches!(&iteravel.tipo, TipoIr::Texto) { "char *" } else { "NebulaLista" }));
                self.nivel += 1;
                if matches!(&iteravel.tipo, TipoIr::Texto) {
                    self.linha(format!("for (size_t {indice} = 0; {indice} < nebula_texto_tamanho({nome_lista}); ++{indice}) {{"));
                    self.nivel += 1;
                    self.linha(format!("{tipo} {} = nebula_texto_indice({nome_lista}, {indice});", Self::identificador(variavel)));
                } else {
                    self.linha(format!("for (size_t {indice} = 0; {indice} < {nome_lista}.tamanho; ++{indice}) {{"));
                    self.nivel += 1;
                    self.linha(format!("{tipo} {} = (({tipo} *){nome_lista}.dados)[{indice}];", Self::identificador(variavel)));
                }
                for item in &corpo.instrucoes { self.emitir_instrucao(item)?; }
                self.nivel -= 1;
                self.linha("}");
                self.nivel -= 1;
                self.linha("}");
            }
            InstrucaoIr::Combinar { valor, casos, padrao } => {
                let temporario = self.temporario("combinar");
                let tipo = Self::tipo(&valor.tipo)?;
                let tipo_valor = valor.tipo.clone();
                let valor = self.expressao(valor)?;
                self.linha(format!("{{ {tipo} {temporario} = {valor}; "));
                self.nivel += 1;
                for (indice, caso) in casos.iter().enumerate() {
                    let comparacao = if matches!(&tipo_valor, TipoIr::Texto) {
                        format!("strcmp({temporario}, {}) == 0", self.expressao(&caso.valor)?)
                    } else {
                        format!("{temporario} == ({})", self.expressao(&caso.valor)?)
                    };
                    self.linha(format!("{}if ({comparacao})", if indice == 0 { "" } else { "else " }));
                    self.emitir_bloco(&caso.corpo)?;
                }
                if let Some(padrao) = padrao {
                    self.linha(if casos.is_empty() { "" } else { "else" });
                    self.emitir_bloco(padrao)?;
                }
                self.nivel -= 1;
                self.linha("}");
            }
            InstrucaoIr::Parar => self.linha("break;"),
            InstrucaoIr::Continuar => self.linha("continue;"),
            InstrucaoIr::Bloco(bloco) => self.emitir_bloco(bloco)?,
            InstrucaoIr::Expressao(valor) => {
                let valor = self.expressao(valor)?;
                self.linha(format!("{valor};"));
            }
        }
        Ok(())
    }

    fn emitir_funcoes(&mut self) -> Result<(), ErroBackend> {
        let funcoes = self.programa.funcoes.clone();
        for funcao in &funcoes {
            self.linha(format!("{} ", Self::assinatura(funcao)?));
            self.emitir_bloco(&funcao.corpo)?;
            self.linha("");
        }
        Ok(())
    }

    fn gerar(mut self) -> Result<String, ErroBackend> {
        let principal = self.programa.funcoes.iter().find(|funcao| funcao.nome == "principal").cloned()
            .ok_or_else(|| ErroBackend {
                codigo: "CGN015",
                mensagem: "O programa precisa declarar a funcao principal.".into(),
            })?;
        if !principal.parametros.is_empty() {
            return Err(ErroBackend {
                codigo: "CGN016",
                mensagem: "A funcao principal nao pode receber parametros.".into(),
            });
        }
        if !matches!(&principal.retorno, TipoIr::Vazio | TipoIr::Booleano | TipoIr::Inteiro { .. }) {
            return Err(ErroBackend {
                codigo: "CGN017",
                mensagem: "A funcao principal deve retornar vazio, booleano ou inteiro.".into(),
            });
        }
        self.emitir_runtime();
        self.linha("");
        self.emitir_tipo_declaracoes()?;
        self.linha("");
        self.emitir_prototipos()?;
        self.emitir_globais()?;
        self.linha("");
        self.emitir_funcoes()?;
        self.linha("int main(int argc, char **argv) {");
        self.nivel += 1;
        self.linha("nebula_argc = argc;");
        self.linha("nebula_argv = argv;");
        self.linha("nebula_inicializar_globais();");
        match principal.retorno {
            TipoIr::Vazio => {
                self.linha("nb_principal();");
                self.linha("return 0;");
            }
            TipoIr::Booleano | TipoIr::Inteiro { .. } => {
                self.linha("return (int)nb_principal();");
            }
            _ => unreachable!("tipo de retorno principal validado antes da emissao"),
        }
        self.nivel -= 1;
        self.linha("}");
        Ok(self.saida)
    }
}

pub fn gerar_c(programa: &ProgramaIr) -> Result<String, ErroBackend> {
    let erros = super::validacao::validar(programa);
    if !erros.is_empty() {
        return Err(ErroBackend {
            codigo: "CGN008",
            mensagem: erros.into_iter().map(|erro| erro.mensagem).collect::<Vec<_>>().join("\n"),
        });
    }
    Gerador::novo(programa).gerar()
}

pub fn escrever_c(programa: &ProgramaIr, destino: impl AsRef<Path>) -> Result<PathBuf, ErroBackend> {
    let caminho = destino.as_ref();
    let codigo = gerar_c(programa)?;
    if let Some(pai) = caminho.parent().filter(|pai| !pai.as_os_str().is_empty()) {
        fs::create_dir_all(pai).map_err(|erro| ErroBackend {
            codigo: "CGN009",
            mensagem: format!("Nao foi possivel criar '{}': {erro}", pai.display()),
        })?;
    }
    fs::write(caminho, codigo).map_err(|erro| ErroBackend {
        codigo: "CGN009",
        mensagem: format!("Nao foi possivel gravar '{}': {erro}", caminho.display()),
    })?;
    Ok(caminho.to_path_buf())
}

pub fn compilar(programa: &ProgramaIr, destino: impl AsRef<Path>) -> Result<PathBuf, ErroBackend> {
    let destino = destino.as_ref();
    let fonte = destino.with_extension("c");
    escrever_c(programa, &fonte)?;
    let compilador = std::env::var_os("CC").unwrap_or_else(|| "cc".into());
    let resultado = Command::new(&compilador)
        .arg("-std=c11")
        .arg("-O2")
        .arg(&fonte)
        .arg("-o")
        .arg(destino)
        .arg("-lm")
        .output()
        .map_err(|erro| ErroBackend {
            codigo: "CGN010",
            mensagem: format!("Nao foi possivel iniciar o compilador C '{}': {erro}", Path::new(&compilador).display()),
        })?;
    if !resultado.status.success() {
        return Err(ErroBackend {
            codigo: "CGN011",
            mensagem: format!(
                "Falha ao compilar o codigo C gerado.\n{}\nFonte gerada: {}",
                String::from_utf8_lossy(&resultado.stderr),
                fonte.display()
            ),
        });
    }
    Ok(destino.to_path_buf())
}


pub fn compilar_objeto(programa: &ProgramaIr, destino: impl AsRef<Path>) -> Result<PathBuf, ErroBackend> {
    let destino = destino.as_ref();
    let fonte = destino.with_extension("c");
    escrever_c(programa, &fonte)?;
    if let Some(pai) = destino.parent().filter(|pai| !pai.as_os_str().is_empty()) {
        fs::create_dir_all(pai).map_err(|erro| ErroBackend {
            codigo: "CGN012",
            mensagem: format!("Nao foi possivel criar '{}': {erro}", pai.display()),
        })?;
    }
    let compilador = std::env::var_os("CC").unwrap_or_else(|| "cc".into());
    let resultado = Command::new(&compilador)
        .arg("-std=c11")
        .arg("-O2")
        .arg("-c")
        .arg(&fonte)
        .arg("-o")
        .arg(destino)
        .output()
        .map_err(|erro| ErroBackend {
            codigo: "CGN013",
            mensagem: format!("Nao foi possivel iniciar o compilador C '{}': {erro}", Path::new(&compilador).display()),
        })?;
    if !resultado.status.success() {
        return Err(ErroBackend {
            codigo: "CGN014",
            mensagem: format!(
                "Falha ao gerar o objeto C.\n{}\nFonte gerada: {}",
                String::from_utf8_lossy(&resultado.stderr),
                fonte.display()
            ),
        });
    }
    Ok(destino.to_path_buf())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ast;
    use crate::codegen::baixar;
    use std::sync::atomic::{AtomicU64, Ordering};

    static CONTADOR_DIRETORIOS: AtomicU64 = AtomicU64::new(0);

    fn programa(codigo: &str) -> ProgramaIr {
        let ast = crate::parser::analisar(codigo).expect("AST valida");
        let resultado = baixar::baixar(&ast);
        assert!(resultado.valido(), "{:?}", resultado.erros);
        resultado.programa.unwrap()
    }

    fn diretorio_temporario() -> PathBuf {
        let id = CONTADOR_DIRETORIOS.fetch_add(1, Ordering::Relaxed);
        let caminho = std::env::temp_dir().join(format!(
            "nebula-codegen-{}-{id}",
            std::process::id()
        ));
        fs::create_dir(&caminho).unwrap();
        caminho
    }

    #[test]
    fn emite_funcoes_operacoes_e_fluxo_de_controle() {
        let ir = programa("funcao somar(a: i32, b: i32) -> i32: { se (a > b): { retornar a + b; }; senao: { retornar b - a; }; }; funcao principal(): { exibir(somar(2, 1)); };");
        let c = gerar_c(&ir).unwrap();
        assert!(c.contains("int32_t nb_somar(int32_t nb_a, int32_t nb_b)"));
        assert!(c.contains("if (((nb_a) > (nb_b)))"));
        assert!(c.contains("return ((nb_a) + (nb_b));"));
    }

    #[test]
    fn emite_estruturas_enums_e_listas() {
        let ir = programa(r#"estrutura Ponto: { x: i32, y: i32; }; sinonimo Estado: { Ativo, Inativo, }; funcao principal(): { variavel ponto: Ponto = Ponto(x = 2, y = 3); variavel valores: lista_i64 = [1, 2, 3]; exibir(ponto.x); exibir(valores[1]); };"#);
        let c = gerar_c(&ir).unwrap();
        assert!(c.contains("struct nb_Ponto"));
        assert!(c.contains("typedef enum nb_Estado"));
        assert!(c.contains("nebula_lista_criar"));
        assert!(c.contains("nb_ponto).nb_x"));
    }

    #[test]
    fn evita_recursao_infinita_ao_exibir_estruturas_recursivas() {
        let ir = programa(
            "estrutura No: { filhos: lista_No; }; funcao principal(): { variavel raiz: No = No(filhos = []); exibir(raiz); };",
        );
        let codigo = gerar_c(&ir).unwrap();
        assert!(codigo.contains("<recursivo>"));
    }

    #[test]
    fn compila_e_executa_programa_nativo() {
        if Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into())).arg("--version").output().is_err() {
            return;
        }
        let ir = programa("funcao principal(): { variavel resultado: i32 = 20 + 22; exibir(resultado); };");
        let diretorio = diretorio_temporario();
        let executavel = diretorio.join("programa");
        compilar(&ir, &executavel).unwrap();
        let saida = Command::new(&executavel).output().unwrap();
        assert!(saida.status.success());
        assert_eq!(String::from_utf8_lossy(&saida.stdout).trim(), "42");
        fs::remove_dir_all(diretorio).unwrap();
    }

    #[test]
    fn compila_concatenacao_comparacao_e_indice_unicode() {
        if Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into())).arg("--version").output().is_err() {
            return;
        }
        let ir = programa(r#"funcao principal(): { variavel mensagem: texto = "olá" + " mundo"; exibir(mensagem); exibir(mensagem[1]); se (mensagem == "olá mundo"): { exibir("texto_ok"); }; };"#);
        let diretorio = diretorio_temporario();
        let executavel = diretorio.join("texto");
        compilar(&ir, &executavel).unwrap();
        let saida = Command::new(&executavel).output().unwrap();
        assert!(saida.status.success());
        assert_eq!(String::from_utf8_lossy(&saida.stdout), "olá mundo\nl\ntexto_ok\n");
        fs::remove_dir_all(diretorio).unwrap();
    }

    #[test]
    fn emite_estruturas_na_ordem_de_dependencia() {
        let ir = programa(
            "estrutura Primeiro: { segundo: Segundo; }; estrutura Segundo: { valor: i32; }; funcao principal(): { variavel primeiro: Primeiro = Primeiro(segundo = Segundo(valor = 7)); exibir(primeiro.segundo.valor); };",
        );
        let codigo = gerar_c(&ir).unwrap();
        let segundo = codigo.find("struct nb_Segundo {").unwrap();
        let primeiro = codigo.find("struct nb_Primeiro {").unwrap();
        assert!(segundo < primeiro);
    }

    #[test]
    fn compila_concatenacao_de_listas() {
        if Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into())).arg("--version").output().is_err() {
            return;
        }
        let ir = programa(
            "funcao principal(): { variavel primeira: lista_i32 = [1, 2]; variavel segunda: lista_i32 = [3]; variavel resultado: lista_i32 = primeira + segunda; exibir(resultado); };",
        );
        let codigo = gerar_c(&ir).unwrap();
        assert!(codigo.contains("nebula_lista_concat"));
        let diretorio = diretorio_temporario();
        let executavel = diretorio.join("listas");
        compilar(&ir, &executavel).unwrap();
        let saida = Command::new(&executavel).output().unwrap();
        assert!(saida.status.success());
        assert_eq!(String::from_utf8_lossy(&saida.stdout).trim(), "[1, 2, 3]");
        fs::remove_dir_all(diretorio).unwrap();
    }

    #[test]
    fn compila_iteracao_de_lista_e_texto() {
        if Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into())).arg("--version").output().is_err() {
            return;
        }
        let ir = programa(r#"funcao principal(): { variavel valores: lista_i64 = [1, 2, 3]; variavel total: i64 = 0; para (valor em valores): { total = total + valor; }; exibir(total); variavel palavra: texto = "á"; para (letra em palavra): { exibir(letra); }; };"#);
        let diretorio = diretorio_temporario();
        let executavel = diretorio.join("listas");
        compilar(&ir, &executavel).unwrap();
        let saida = Command::new(&executavel).output().unwrap();
        assert!(saida.status.success());
        assert_eq!(String::from_utf8_lossy(&saida.stdout), "6\ná\n");
        fs::remove_dir_all(diretorio).unwrap();
    }

    #[test]
    fn compila_e_exibe_listas_estruturas_e_enumeracoes() {
        if Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into())).arg("--version").output().is_err() {
            return;
        }
        let ir = programa(r#"estrutura Pessoa: { nome: texto, idade: i32; }; sinonimo Estado: { Ativo, Inativo, }; funcao principal(): { variavel pessoa: Pessoa = Pessoa(nome = "Ana", idade = 30); variavel estado: Estado = Estado.Ativo; variavel valores: lista_i64 = [1, 2, 3]; exibir(pessoa); exibir(estado); exibir(valores); };"#);
        let diretorio = diretorio_temporario();
        let executavel = diretorio.join("exibicao");
        compilar(&ir, &executavel).unwrap();
        let saida = Command::new(&executavel).output().unwrap();
        assert!(saida.status.success());
        assert_eq!(
            String::from_utf8_lossy(&saida.stdout),
            "Pessoa(idade = 30, nome = Ana)\nEstado.Ativo\n[1, 2, 3]\n"
        );
        fs::remove_dir_all(diretorio).unwrap();
    }

    #[test]
    fn preserva_codigo_de_saida_da_funcao_principal_inteira() {
        if Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into())).arg("--version").output().is_err() {
            return;
        }
        let ir = programa("funcao principal() -> i32: { retornar 7; };");
        let diretorio = diretorio_temporario();
        let executavel = diretorio.join("codigo_saida");
        compilar(&ir, &executavel).unwrap();
        let saida = Command::new(&executavel).status().unwrap();
        assert_eq!(saida.code(), Some(7));
        fs::remove_dir_all(diretorio).unwrap();
    }

    #[test]
    fn preserva_codigo_de_saida_da_funcao_principal_booleana() {
        if Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into())).arg("--version").output().is_err() {
            return;
        }
        let ir = programa("funcao principal() -> booleano: { retornar verdadeiro; };");
        let diretorio = diretorio_temporario();
        let executavel = diretorio.join("codigo_saida_booleano");
        compilar(&ir, &executavel).unwrap();
        let saida = Command::new(&executavel).status().unwrap();
        assert_eq!(saida.code(), Some(1));
        fs::remove_dir_all(diretorio).unwrap();
    }

    #[test]
    fn escapa_controles_sem_ambiguidades_de_sequencia_hexadecimal() {
        assert_eq!(Gerador::literal_texto("\u{0001}a"), "\"\\001a\"");
        assert_eq!(Gerador::literal_texto("\0"), "\"\\000\"");
    }

    #[test]
    fn compila_enquanto_combinar_parar_e_continuar() {
        if Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into())).arg("--version").output().is_err() {
            return;
        }
        let ir = programa(
            "global variavel limite: i32 = 5; funcao principal(): { variavel contador: i32 = 0; enquanto (contador < limite): { contador = contador + 1; se (contador == 2): { continuar; }; se (contador == 5): { parar; }; }; combinar contador: { caso 5: { exibir(\"fluxo_ok\"); }; padrao: { exibir(\"fluxo_falhou\"); }; }; };"
        );
        let diretorio = diretorio_temporario();
        let executavel = diretorio.join("fluxo");
        compilar(&ir, &executavel).unwrap();
        let saida = Command::new(&executavel).output().unwrap();
        assert!(saida.status.success());
        assert_eq!(String::from_utf8_lossy(&saida.stdout), "fluxo_ok\n");
        fs::remove_dir_all(diretorio).unwrap();
    }

    #[test]
    fn compila_leitura_escrita_e_argumentos_cli() {
        if Command::new(std::env::var_os("CC").unwrap_or_else(|| "cc".into())).arg("--version").output().is_err() {
            return;
        }
        let diretorio = diretorio_temporario();
        let caminho = diretorio.join("dados.txt");
        let codigo = format!(
            r#"funcao principal(): {{ [escrita]("{caminho}", "nebula"); exibir([leitura]("{caminho}")); exibir(argumentos_cli()); }};"#,
            caminho = caminho.display()
        );
        let ir = programa(&codigo);
        let executavel = diretorio.join("io");
        compilar(&ir, &executavel).unwrap();
        let saida = Command::new(&executavel)
            .args(["alpha", "beta"])
            .output()
            .unwrap();
        assert!(saida.status.success());
        assert_eq!(
            String::from_utf8_lossy(&saida.stdout),
            "nebula\n[alpha, beta]\n"
        );
        fs::remove_dir_all(diretorio).unwrap();
    }

    #[test]
    fn rejeita_tipo_desconhecido_antes_de_emitir_codigo() {
        let ir = ProgramaIr { declaracoes: vec![], funcoes: vec![FuncaoIr {
            nome: "principal".into(), parametros: vec![], retorno: TipoIr::Vazio,
            corpo: BlocoIr { instrucoes: vec![InstrucaoIr::Expressao(ExpressaoIr {
                tipo: TipoIr::Desconhecido, intervalo: ast::Intervalo::default(),
                valor: ExpressaoIrTipo::Variavel("ausente".into()),
            })] }, publica: true,
        }]};
        assert!(gerar_c(&ir).is_err());
    }
}
