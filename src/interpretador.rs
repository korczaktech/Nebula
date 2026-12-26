//! Interpretador de bootstrap da linguagem Nebula (V0).

use crate::ast::*;
use crate::semantica;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

const LIMITE_PASSOS: usize = 1_000_000;
const LIMITE_RECURSAO: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub enum Valor {
    Inteiro(i128),
    Decimal(f64),
    Booleano(bool),
    Caractere(char),
    Texto(String),
    Lista(Vec<Valor>),
    Estrutura {
        tipo: String,
        campos: HashMap<String, Valor>,
    },
    Enumeracao {
        tipo: String,
        variante: String,
    },
    Nulo,
    Vazio,
}

impl fmt::Display for Valor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inteiro(v) => write!(f, "{v}"),
            Self::Decimal(v) => write!(f, "{v}"),
            Self::Booleano(v) => write!(f, "{}", if *v { "verdadeiro" } else { "falso" }),
            Self::Caractere(v) => write!(f, "{v}"),
            Self::Texto(v) => f.write_str(v),
            Self::Lista(v) => {
                let itens = v
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "[{itens}]")
            }
            Self::Estrutura { tipo, campos } => {
                let mut nomes = campos.keys().cloned().collect::<Vec<_>>();
                nomes.sort();
                let itens = nomes
                    .iter()
                    .map(|n| format!("{n} = {}", campos[n]))
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{tipo}({itens})")
            }
            Self::Enumeracao { tipo, variante } => write!(f, "{tipo}.{variante}"),
            Self::Nulo => f.write_str("nulo"),
            Self::Vazio => f.write_str(""),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErroExecucao {
    pub mensagem: String,
    pub intervalo: Intervalo,
}

impl fmt::Display for ErroExecucao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} na linha {}, coluna {}",
            self.mensagem, self.intervalo.inicio.linha, self.intervalo.inicio.coluna
        )
    }
}
impl std::error::Error for ErroExecucao {}

#[derive(Clone, Debug, PartialEq)]
pub struct ResultadoExecucao {
    pub valor: Valor,
    pub saida: String,
}

#[derive(Clone)]
struct FuncaoRegistrada {
    funcao: Funcao,
}

#[derive(Clone, Debug)]
enum SegmentoAcesso {
    Campo(String),
    Indice(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Fluxo {
    Normal,
    Retorno,
    Parar,
    Continuar,
}

pub struct Interpretador {
    escopos: Vec<HashMap<String, Valor>>,
    constantes: Vec<HashMap<String, bool>>,
    funcoes: HashMap<String, FuncaoRegistrada>,
    estruturas: HashMap<String, Vec<String>>,
    enumeracoes: HashMap<String, Vec<String>>,
    importacoes: HashMap<(Option<String>, String), String>,
    tipos_importados: HashMap<(Option<String>, String), String>,
    argumentos: Vec<String>,
    saida: String,
    passos: usize,
    profundidade: usize,
    retorno: Valor,
    modulo_atual: Option<String>,
    modulos_inicializados: HashSet<String>,
}

impl Interpretador {
    pub fn novo(argumentos: Vec<String>) -> Self {
        Self {
            escopos: vec![HashMap::new()],
            constantes: vec![HashMap::new()],
            funcoes: HashMap::new(),
            estruturas: HashMap::new(),
            enumeracoes: HashMap::new(),
            importacoes: HashMap::new(),
            tipos_importados: HashMap::new(),
            argumentos,
            saida: String::new(),
            passos: 0,
            profundidade: 0,
            retorno: Valor::Vazio,
            modulo_atual: None,
            modulos_inicializados: HashSet::new(),
        }
    }

    pub fn executar(
        programa: &Programa,
        argumentos: Vec<String>,
    ) -> Result<ResultadoExecucao, ErroExecucao> {
        let semantica = semantica::analisar(programa);
        if !semantica.valido() {
            let mensagens = semantica
                .erros
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("\n");
            return Err(ErroExecucao {
                mensagem: format!("Programa reprovado na análise semântica:\n{mensagens}"),
                intervalo: programa.intervalo,
            });
        }
        let mut interpretador = Self::novo(argumentos);
        interpretador.registrar_itens(&programa.itens, None);
        let itens = interpretador.itens_executaveis(&programa.itens);
        for item in itens {
            match interpretador.executar_item(item)? {
                Fluxo::Normal => {}
                _ => {
                    return Err(interpretador.erro(
                        "Fluxo de controle invalido no escopo global.",
                        programa.intervalo,
                    ));
                }
            }
        }
        let entrada = if interpretador.funcoes.contains_key("principal") {
            Some("principal")
        } else if interpretador.funcoes.contains_key("main") {
            Some("main")
        } else {
            None
        };
        let valor = if let Some(nome) = entrada {
            interpretador.chamar(nome, Vec::new(), programa.intervalo)?
        } else {
            Valor::Vazio
        };
        Ok(ResultadoExecucao {
            valor,
            saida: interpretador.saida,
        })
    }

    fn erro(&self, mensagem: impl Into<String>, intervalo: Intervalo) -> ErroExecucao {
        ErroExecucao {
            mensagem: mensagem.into(),
            intervalo,
        }
    }

    fn registrar_itens(&mut self, itens: &[Item], modulo: Option<&str>) {
        for item in itens {
            let Item::Declaracao(declaracao) = item else {
                continue;
            };
            match declaracao {
                Declaracao::Funcao(funcao) => {
                    let nome = modulo
                        .map(|m| format!("{m}.{}", funcao.nome))
                        .unwrap_or_else(|| funcao.nome.clone());
                    self.funcoes.insert(
                        nome,
                        FuncaoRegistrada {
                            funcao: funcao.clone(),
                        },
                    );
                }
                Declaracao::Estrutura(estrutura) => {
                    let nome = modulo
                        .map(|modulo| format!("{modulo}.{}", estrutura.nome))
                        .unwrap_or_else(|| estrutura.nome.clone());
                    self.estruturas.insert(
                        nome,
                        estrutura.campos.iter().map(|c| c.nome.clone()).collect(),
                    );
                }
                Declaracao::Enumeracao(enumeracao) => {
                    let nome = modulo
                        .map(|modulo| format!("{modulo}.{}", enumeracao.nome))
                        .unwrap_or_else(|| enumeracao.nome.clone());
                    self.enumeracoes.insert(
                        nome,
                        enumeracao
                            .variantes
                            .iter()
                            .map(|v| v.nome.clone())
                            .collect(),
                    );
                }
                Declaracao::Modulo(m) => self.registrar_itens(&m.itens, Some(&m.nome)),
                _ => {}
            }
        }
    }

    fn itens_executaveis<'a>(&self, itens: &'a [Item]) -> Vec<&'a Item> {
        itens
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    Item::Instrucao(_)
                        | Item::Declaracao(
                            Declaracao::Variavel(_)
                                | Declaracao::Constante(_)
                                | Declaracao::Modulo(_)
                                | Declaracao::Importacao(_)
                        )
                )
            })
            .collect()
    }

    fn executar_item(&mut self, item: &Item) -> Result<Fluxo, ErroExecucao> {
        match item {
            Item::Instrucao(i) => self.executar_instrucao(i),
            Item::Declaracao(d) => self.executar_declaracao(d),
        }
    }

    fn executar_declaracao(&mut self, declaracao: &Declaracao) -> Result<Fluxo, ErroExecucao> {
        match declaracao {
            Declaracao::Variavel(v) => {
                let valor = self.avaliar(&v.inicializador)?;
                self.declarar(v.nome.clone(), valor, false, v.intervalo)?;
            }
            Declaracao::Constante(c) => {
                let valor = self.avaliar(&c.valor)?;
                self.declarar(c.nome.clone(), valor, true, c.intervalo)?;
            }
            Declaracao::Modulo(m) => {
                if !self.modulos_inicializados.insert(m.nome.clone()) {
                    return Ok(Fluxo::Normal);
                }
                let modulo_anterior = self.modulo_atual.clone();
                self.modulo_atual = Some(m.nome.clone());
                let execucao = (|| {
                    for item in &m.itens {
                        match item {
                            Item::Declaracao(Declaracao::Variavel(v)) => {
                                let valor = self.avaliar(&v.inicializador)?;
                                self.declarar_qualificado(
                                    format!("{}.{}", m.nome, v.nome),
                                    valor,
                                    false,
                                    v.intervalo,
                                )?;
                            }
                            Item::Declaracao(Declaracao::Constante(c)) => {
                                let valor = self.avaliar(&c.valor)?;
                                self.declarar_qualificado(
                                    format!("{}.{}", m.nome, c.nome),
                                    valor,
                                    true,
                                    c.intervalo,
                                )?;
                            }
                            Item::Declaracao(Declaracao::Importacao(importacao)) => {
                                self.executar_declaracao(&Declaracao::Importacao(
                                    importacao.clone(),
                                ))?;
                            }
                            Item::Declaracao(Declaracao::Modulo(modulo)) => {
                                self.executar_declaracao(&Declaracao::Modulo(modulo.clone()))?;
                            }
                            Item::Instrucao(instrucao) => {
                                let fluxo = self.executar_instrucao(instrucao)?;
                                if fluxo != Fluxo::Normal {
                                    return Err(self.erro(
                                        "Fluxo de controle invalido durante a inicializacao do modulo.",
                                        instrucao.intervalo(),
                                    ));
                                }
                            }
                            _ => {}
                        }
                    }
                    Ok(())
                })();
                self.modulo_atual = modulo_anterior;
                execucao?;
            }
            Declaracao::Importacao(i) => {
                let qualificado = format!("{}.{}", i.biblioteca, i.recurso);
                if self.funcoes.contains_key(&qualificado) {
                    self.importacoes
                        .insert((self.modulo_atual.clone(), i.recurso.clone()), qualificado);
                } else if self.estruturas.contains_key(&qualificado)
                    || self.enumeracoes.contains_key(&qualificado)
                {
                    self.tipos_importados
                        .insert((self.modulo_atual.clone(), i.recurso.clone()), qualificado);
                } else if let Some(valor) = self.buscar(&qualificado).cloned() {
                    if let Some(modulo) = &self.modulo_atual {
                        self.declarar_qualificado(
                            format!("{modulo}.{}", i.recurso),
                            valor,
                            false,
                            i.intervalo,
                        )?;
                    } else {
                        self.declarar(i.recurso.clone(), valor, false, i.intervalo)?;
                    }
                } else {
                    return Err(self.erro(
                        format!(
                            "Recurso importado '{}({})' nao existe ou nao possui implementacao publica.",
                            i.biblioteca, i.recurso
                        ),
                        i.intervalo,
                    ));
                }
            }
            _ => {}
        }
        Ok(Fluxo::Normal)
    }

    fn executar_instrucao(&mut self, instrucao: &Instrucao) -> Result<Fluxo, ErroExecucao> {
        self.passo(instrucao.intervalo())?;
        match instrucao {
            Instrucao::Declaracao(d) => {
                self.executar_declaracao(d)?;
            }
            Instrucao::Atribuicao(a) => {
                let valor = self.avaliar(&a.valor)?;
                self.atribuir(&a.alvo, valor, a.intervalo)?;
            }
            Instrucao::Retorno(r) => {
                self.retorno = if let Some(v) = &r.valor {
                    self.avaliar(v)?
                } else {
                    Valor::Vazio
                };
                return Ok(Fluxo::Retorno);
            }
            Instrucao::Exibicao(e) => {
                let valor = self.avaliar(&e.valor)?;
                self.saida.push_str(&valor.to_string());
                self.saida.push('\n');
                println!("{valor}");
                io::stdout().flush().map_err(|erro| {
                    self.erro(format!("Falha ao escrever saida: {erro}"), e.intervalo)
                })?;
            }
            Instrucao::EscritaArquivo(e) => {
                let caminho = self.avaliar(&e.caminho)?;
                let conteudo = self.avaliar(&e.conteudo)?;
                let caminho = self.como_texto(caminho, e.intervalo)?;
                fs::write(&caminho, conteudo.to_string()).map_err(|erro| {
                    self.erro(
                        format!("Falha ao escrever '{caminho}': {erro}"),
                        e.intervalo,
                    )
                })?;
            }
            Instrucao::Condicional(c) => {
                let condicao = self.avaliar(&c.condicao)?;
                if self.como_booleano(condicao, c.intervalo)? {
                    return self.executar_bloco(&c.corpo);
                } else if let Some(alternativa) = &c.alternativa {
                    return self.executar_bloco(alternativa);
                }
            }
            Instrucao::Enquanto(l) => {
                let mut iteracoes = 0usize;
                loop {
                    let valor_condicao = self.avaliar(&l.condicao)?;
                    if !self.como_booleano(valor_condicao, l.intervalo)? {
                        break;
                    }
                    iteracoes += 1;
                    if iteracoes > LIMITE_PASSOS {
                        return Err(self.erro("Limite de iteracoes do laco excedido.", l.intervalo));
                    }
                    match self.executar_bloco(&l.corpo)? {
                        Fluxo::Normal | Fluxo::Continuar => {}
                        Fluxo::Parar => break,
                        fluxo @ Fluxo::Retorno => return Ok(fluxo),
                    }
                }
            }
            Instrucao::Para(l) => {
                let iteravel = self.avaliar(&l.iteravel)?;
                let itens = match iteravel {
                    Valor::Lista(v) => v,
                    Valor::Texto(v) => v.chars().map(Valor::Caractere).collect(),
                    _ => {
                        return Err(self.erro(
                            "A expressao de 'para' precisa ser uma lista ou texto.",
                            l.intervalo,
                        ));
                    }
                };
                for item in itens {
                    self.abrir_escopo();
                    let execucao = (|| {
                        self.declarar(l.variavel.clone(), item, false, l.intervalo)?;
                        self.executar_bloco(&l.corpo)
                    })();
                    self.fechar_escopo();
                    match execucao? {
                        Fluxo::Normal | Fluxo::Continuar => {}
                        Fluxo::Parar => break,
                        Fluxo::Retorno => return Ok(Fluxo::Retorno),
                    }
                }
            }
            Instrucao::Combinar(c) => {
                let alvo = self.avaliar(&c.valor)?;
                for caso in &c.casos {
                    let valor = self.avaliar(&caso.valor)?;
                    if valor == alvo {
                        return self.executar_bloco(&caso.corpo);
                    }
                }
                if let Some(padrao) = &c.padrao {
                    return self.executar_bloco(padrao);
                }
            }
            Instrucao::Parar(_) => return Ok(Fluxo::Parar),
            Instrucao::Continuar(_) => return Ok(Fluxo::Continuar),
            Instrucao::Bloco(b) => return self.executar_bloco(b),
            Instrucao::Expressao(e) => {
                let _ = self.avaliar(e)?;
            }
        }
        Ok(Fluxo::Normal)
    }

    fn executar_bloco(&mut self, bloco: &Bloco) -> Result<Fluxo, ErroExecucao> {
        self.abrir_escopo();
        let resultado = (|| {
            for instrucao in &bloco.instrucoes {
                let fluxo = self.executar_instrucao(instrucao)?;
                if fluxo != Fluxo::Normal {
                    return Ok(fluxo);
                }
            }
            Ok(Fluxo::Normal)
        })();
        self.fechar_escopo();
        resultado
    }

    fn avaliar(&mut self, expressao: &Expressao) -> Result<Valor, ErroExecucao> {
        self.passo(expressao.intervalo)?;
        match &expressao.tipo {
            ExpressaoTipo::Literal(l) => Ok(match l {
                Literal::Inteiro(v) => Valor::Inteiro(*v),
                Literal::Decimal(v) => Valor::Decimal(*v),
                Literal::Texto(v) => Valor::Texto(v.clone()),
                Literal::Caractere(v) => Valor::Caractere(*v),
                Literal::Booleano(v) => Valor::Booleano(*v),
                Literal::Nulo => Valor::Nulo,
            }),
            ExpressaoTipo::Identificador(nome) => self.buscar(nome).cloned().ok_or_else(|| {
                self.erro(
                    format!("Identificador '{nome}' nao encontrado em runtime."),
                    expressao.intervalo,
                )
            }),
            ExpressaoTipo::Unaria { operador, operando } => {
                let valor = self.avaliar(operando)?;
                match (operador, valor) {
                    (OperadorUnario::Nao, Valor::Booleano(v)) => Ok(Valor::Booleano(!v)),
                    (OperadorUnario::Negativo, Valor::Inteiro(v)) => {
                        v.checked_neg().map(Valor::Inteiro).ok_or_else(|| {
                            self.erro("Overflow em negacao inteira.", expressao.intervalo)
                        })
                    }
                    (OperadorUnario::Negativo, Valor::Decimal(v)) => Ok(Valor::Decimal(-v)),
                    (OperadorUnario::Positivo, v @ (Valor::Inteiro(_) | Valor::Decimal(_))) => {
                        Ok(v)
                    }
                    _ => Err(self.erro(
                        "Operador unario aplicado a tipo invalido.",
                        expressao.intervalo,
                    )),
                }
            }
            ExpressaoTipo::Binaria {
                esquerda,
                operador,
                direita,
            } => {
                let a = self.avaliar(esquerda)?;
                if *operador == OperadorBinario::E && a == Valor::Booleano(false) {
                    return Ok(Valor::Booleano(false));
                }
                if *operador == OperadorBinario::Ou && a == Valor::Booleano(true) {
                    return Ok(Valor::Booleano(true));
                }
                let b = self.avaliar(direita)?;
                self.operar(a, *operador, b, expressao.intervalo)
            }
            ExpressaoTipo::Chamada {
                chamada,
                argumentos,
            } => {
                let nome = self.nome_chamada(chamada)?;
                let mut valores = Vec::new();
                for argumento in argumentos {
                    valores.push(self.avaliar(argumento)?);
                }
                self.chamar(&nome, valores, expressao.intervalo)
            }
            ExpressaoTipo::AcessoMembro { objeto, membro } => {
                if let ExpressaoTipo::Identificador(tipo) = &objeto.tipo {
                    let tipo_qualificado = self
                        .tipos_importados
                        .get(&(self.modulo_atual.clone(), tipo.clone()))
                        .or_else(|| self.tipos_importados.get(&(None, tipo.clone())))
                        .cloned()
                        .or_else(|| {
                            let local = self
                                .modulo_atual
                                .as_ref()
                                .map(|modulo| format!("{modulo}.{tipo}"));
                            local.filter(|nome| self.enumeracoes.contains_key(nome))
                        })
                        .unwrap_or_else(|| tipo.clone());
                    if self
                        .enumeracoes
                        .get(&tipo_qualificado)
                        .is_some_and(|variantes| variantes.contains(membro))
                    {
                        return Ok(Valor::Enumeracao {
                            tipo: tipo_qualificado,
                            variante: membro.clone(),
                        });
                    }
                }
                if let Ok(prefixo) = self.nome_chamada(objeto) {
                    let qualificado = format!("{prefixo}.{membro}");
                    if let Some(valor) = self.buscar(&qualificado) {
                        return Ok(valor.clone());
                    }
                }
                match self.avaliar(objeto)? {
                    Valor::Estrutura { campos, .. } => {
                        campos.get(membro).cloned().ok_or_else(|| {
                            self.erro(
                                format!("Campo '{membro}' inexistente."),
                                expressao.intervalo,
                            )
                        })
                    }
                    Valor::Texto(texto) if membro == "tamanho" => {
                        Ok(Valor::Inteiro(texto.chars().count() as i128))
                    }
                    _ => Err(self.erro(
                        format!("Acesso ao membro '{membro}' invalido."),
                        expressao.intervalo,
                    )),
                }
            }
            ExpressaoTipo::AcessoIndice { objeto, indice } => {
                let objeto = self.avaliar(objeto)?;
                let valor_indice = self.avaliar(indice)?;
                let indice = self.como_indice(valor_indice, expressao.intervalo)?;
                match objeto {
                    Valor::Lista(v) => v.get(indice).cloned().ok_or_else(|| {
                        self.erro("Indice fora dos limites da lista.", expressao.intervalo)
                    }),
                    Valor::Texto(v) => {
                        v.chars().nth(indice).map(Valor::Caractere).ok_or_else(|| {
                            self.erro("Indice fora dos limites do texto.", expressao.intervalo)
                        })
                    }
                    _ => Err(self.erro(
                        "Somente listas e textos aceitam indice.",
                        expressao.intervalo,
                    )),
                }
            }
            ExpressaoTipo::Lista(itens) => {
                let mut valores = Vec::new();
                for item in itens {
                    valores.push(self.avaliar(item)?);
                }
                Ok(Valor::Lista(valores))
            }
            ExpressaoTipo::ConstrutorEstrutura { nome, campos } => {
                let nome_qualificado = self
                    .tipos_importados
                    .get(&(self.modulo_atual.clone(), nome.clone()))
                    .or_else(|| self.tipos_importados.get(&(None, nome.clone())))
                    .cloned()
                    .or_else(|| {
                        let local = self
                            .modulo_atual
                            .as_ref()
                            .map(|modulo| format!("{modulo}.{nome}"));
                        local.filter(|nome| self.estruturas.contains_key(nome))
                    })
                    .unwrap_or_else(|| nome.clone());
                let declarados =
                    self.estruturas
                        .get(&nome_qualificado)
                        .cloned()
                        .ok_or_else(|| {
                            self.erro(
                                format!("Estrutura '{nome}' nao declarada."),
                                expressao.intervalo,
                            )
                        })?;
                let mut valores = HashMap::new();
                for campo in campos {
                    if !declarados.contains(&campo.nome) {
                        return Err(self.erro(
                            format!("Campo '{}' nao pertence a estrutura '{nome}'.", campo.nome),
                            campo.intervalo,
                        ));
                    }
                    valores.insert(campo.nome.clone(), self.avaliar(&campo.valor)?);
                }
                for campo in declarados {
                    if !valores.contains_key(&campo) {
                        return Err(self.erro(
                            format!("Campo '{campo}' ausente no construtor de '{nome}'."),
                            expressao.intervalo,
                        ));
                    }
                }
                Ok(Valor::Estrutura {
                    tipo: nome_qualificado,
                    campos: valores,
                })
            }
            ExpressaoTipo::LeituraArquivo { caminho } => {
                let valor_caminho = self.avaliar(caminho)?;
                let caminho = self.como_texto(valor_caminho, expressao.intervalo)?;
                fs::read_to_string(&caminho).map(Valor::Texto).map_err(|e| {
                    self.erro(
                        format!("Falha ao ler '{caminho}': {e}"),
                        expressao.intervalo,
                    )
                })
            }
            ExpressaoTipo::ArgumentosCli => Ok(Valor::Lista(
                self.argumentos.iter().cloned().map(Valor::Texto).collect(),
            )),
            ExpressaoTipo::Agrupada(e) => self.avaliar(e),
        }
    }

    fn operar(
        &self,
        a: Valor,
        op: OperadorBinario,
        b: Valor,
        intervalo: Intervalo,
    ) -> Result<Valor, ErroExecucao> {
        use OperadorBinario::*;
        let erro = || self.erro("Operandos incompativeis para o operador.", intervalo);
        match (a, op, b) {
            (Valor::Inteiro(a), Soma, Valor::Inteiro(b)) => a
                .checked_add(b)
                .map(Valor::Inteiro)
                .ok_or_else(|| self.erro("Overflow em soma.", intervalo)),
            (Valor::Inteiro(a), Subtracao, Valor::Inteiro(b)) => a
                .checked_sub(b)
                .map(Valor::Inteiro)
                .ok_or_else(|| self.erro("Overflow em subtracao.", intervalo)),
            (Valor::Inteiro(a), Multiplicacao, Valor::Inteiro(b)) => a
                .checked_mul(b)
                .map(Valor::Inteiro)
                .ok_or_else(|| self.erro("Overflow em multiplicacao.", intervalo)),
            (Valor::Inteiro(_), Divisao, Valor::Inteiro(0))
            | (Valor::Inteiro(_), Modulo, Valor::Inteiro(0)) => {
                Err(self.erro("Divisao ou modulo por zero.", intervalo))
            }
            (Valor::Inteiro(a), Divisao, Valor::Inteiro(b)) => a
                .checked_div(b)
                .map(Valor::Inteiro)
                .ok_or_else(|| self.erro("Overflow em divisao.", intervalo)),
            (Valor::Inteiro(a), Modulo, Valor::Inteiro(b)) => a
                .checked_rem(b)
                .map(Valor::Inteiro)
                .ok_or_else(|| self.erro("Overflow em modulo.", intervalo)),
            (Valor::Decimal(a), Soma, Valor::Decimal(b)) => Ok(Valor::Decimal(a + b)),
            (Valor::Decimal(a), Subtracao, Valor::Decimal(b)) => Ok(Valor::Decimal(a - b)),
            (Valor::Decimal(a), Multiplicacao, Valor::Decimal(b)) => Ok(Valor::Decimal(a * b)),
            (Valor::Decimal(_), Divisao, Valor::Decimal(0.0)) => {
                Err(self.erro("Divisao por zero.", intervalo))
            }
            (Valor::Decimal(a), Divisao, Valor::Decimal(b)) => Ok(Valor::Decimal(a / b)),
            (Valor::Texto(a), Soma, Valor::Texto(b)) => Ok(Valor::Texto(a + &b)),
            (Valor::Lista(mut a), Soma, Valor::Lista(b)) => {
                a.extend(b);
                Ok(Valor::Lista(a))
            }
            (a, Igual, b) => Ok(Valor::Booleano(a == b)),
            (a, Diferente, b) => Ok(Valor::Booleano(a != b)),
            (Valor::Inteiro(a), Menor, Valor::Inteiro(b)) => Ok(Valor::Booleano(a < b)),
            (Valor::Inteiro(a), Maior, Valor::Inteiro(b)) => Ok(Valor::Booleano(a > b)),
            (Valor::Inteiro(a), MenorOuIgual, Valor::Inteiro(b)) => Ok(Valor::Booleano(a <= b)),
            (Valor::Inteiro(a), MaiorOuIgual, Valor::Inteiro(b)) => Ok(Valor::Booleano(a >= b)),
            (Valor::Decimal(a), Menor, Valor::Decimal(b)) => Ok(Valor::Booleano(a < b)),
            (Valor::Decimal(a), Maior, Valor::Decimal(b)) => Ok(Valor::Booleano(a > b)),
            (Valor::Decimal(a), MenorOuIgual, Valor::Decimal(b)) => Ok(Valor::Booleano(a <= b)),
            (Valor::Decimal(a), MaiorOuIgual, Valor::Decimal(b)) => Ok(Valor::Booleano(a >= b)),
            (Valor::Caractere(a), Menor, Valor::Caractere(b)) => Ok(Valor::Booleano(a < b)),
            (Valor::Caractere(a), Maior, Valor::Caractere(b)) => Ok(Valor::Booleano(a > b)),
            (Valor::Booleano(a), E, Valor::Booleano(b)) => Ok(Valor::Booleano(a && b)),
            (Valor::Booleano(a), Ou, Valor::Booleano(b)) => Ok(Valor::Booleano(a || b)),
            _ => Err(erro()),
        }
    }

    fn chamar(
        &mut self,
        nome: &str,
        argumentos: Vec<Valor>,
        intervalo: Intervalo,
    ) -> Result<Valor, ErroExecucao> {
        if matches!(
            nome,
            "lexer_tokens_anexar"
                | "semantica_simbolos_anexar"
                | "caracteres_texto"
                | "tamanho_texto"
                | "texto_anexar_linha_mutavel"
                | "texto_liberar_mutavel"
                | "arquivo_anexar_texto"
                | "tamanho_bytes_texto"
                | "caractere_em_byte"
                | "tamanho_lista_car"
                | "tamanho_bytes_car"
                | "eh_espaco"
                | "eh_alfabetico"
                | "eh_digito_ascii"
                | "car_para_texto"
                | "juntar_caracteres"
                | "comeca_com"
                | "remover_prefixo"
                | "contem_texto"
                | "substituir_texto"
                | "converter_i128"
                | "operar_i128"
                | "comparar_i128"
                | "texto_de_d64"
                | "arquivo_existe"
                | "diretorio_de"
                | "juntar_caminho"
                | "caminho_canonico"
                | "caminho_dentro_de"
                | "converter_d64"
        ) {
            return match nome {
                "lexer_tokens_anexar" | "semantica_simbolos_anexar" => match argumentos.as_slice() {
                    [Valor::Lista(valores), Valor::Lista(novos)] => {
                        let mut resultado = valores.clone();
                        resultado.extend(novos.iter().cloned());
                        Ok(Valor::Lista(resultado))
                    }
                    _ => Err(self.erro(
                        "A operacao de anexacao espera duas listas compativeis.",
                        intervalo,
                    )),
                },
                "tamanho_texto" => match argumentos.as_slice() {
                    [Valor::Texto(valor)] => Ok(Valor::Inteiro(valor.chars().count() as i128)),
                    _ => Err(self.erro("tamanho_texto espera um argumento texto.", intervalo)),
                },
                "texto_anexar_linha_mutavel" => match argumentos.as_slice() {
                    [Valor::Texto(base), Valor::Inteiro(nivel), Valor::Texto(conteudo)] if *nivel >= 0 => {
                        let nivel = usize::try_from(*nivel).unwrap_or(usize::MAX).min(1_000_000);
                        let capacidade = base.len().saturating_add(nivel.saturating_mul(4))
                            .saturating_add(conteudo.len()).saturating_add(1);
                        let mut resultado = String::with_capacity(capacidade);
                        resultado.push_str(base);
                        for _ in 0..nivel {
                            resultado.push_str("    ");
                        }
                        resultado.push_str(conteudo);
                        resultado.push('\n');
                        Ok(Valor::Texto(resultado))
                    }
                    _ => Err(self.erro("texto_anexar_linha_mutavel espera texto, nivel e texto.", intervalo)),
                },
                "texto_liberar_mutavel" => match argumentos.as_slice() {
                    [Valor::Texto(_)] => Ok(Valor::Nulo),
                    _ => Err(self.erro("texto_liberar_mutavel espera um texto.", intervalo)),
                },
                "arquivo_anexar_texto" => match argumentos.as_slice() {
                    [Valor::Texto(caminho), Valor::Texto(conteudo)] => {
                        let resultado = fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open(caminho)
                            .and_then(|mut arquivo| arquivo.write_all(conteudo.as_bytes()));
                        Ok(Valor::Booleano(resultado.is_ok()))
                    }
                    _ => Err(self.erro("arquivo_anexar_texto espera caminho e conteudo texto.", intervalo)),
                },
                "tamanho_bytes_texto" => match argumentos.as_slice() {
                    [Valor::Texto(valor)] => Ok(Valor::Inteiro(valor.len() as i128)),
                    _ => Err(self.erro("tamanho_bytes_texto espera um argumento texto.", intervalo)),
                },
                "caractere_em_byte" => match argumentos.as_slice() {
                    [Valor::Texto(valor), Valor::Inteiro(indice)] if *indice >= 0 => {
                        let indice = usize::try_from(*indice).unwrap_or(usize::MAX);
                        valor.get(indice..).and_then(|fatia| fatia.chars().next())
                            .map(Valor::Caractere)
                            .ok_or_else(|| self.erro("Indice de byte invalido para o texto.", intervalo))
                    }
                    _ => Err(self.erro("caractere_em_byte espera texto e indice de byte.", intervalo)),
                },
                "caracteres_texto" => match argumentos.as_slice() {
                    [Valor::Texto(valor)] => {
                        Ok(Valor::Lista(valor.chars().map(Valor::Caractere).collect()))
                    }
                    _ => Err(self.erro("caracteres_texto espera um argumento texto.", intervalo)),
                },
                "tamanho_lista_car" => match argumentos.as_slice() {
                    [Valor::Lista(valores)]
                        if valores.iter().all(|v| matches!(v, Valor::Caractere(_))) =>
                    {
                        Ok(Valor::Inteiro(valores.len() as i128))
                    }
                    _ => Err(self.erro(
                        "tamanho_lista_car espera uma lista de caracteres.",
                        intervalo,
                    )),
                },
                "tamanho_bytes_car" => match argumentos.as_slice() {
                    [Valor::Caractere(valor)] => Ok(Valor::Inteiro(valor.len_utf8() as i128)),
                    _ => Err(self.erro("tamanho_bytes_car espera um caractere.", intervalo)),
                },
                "eh_espaco" => match argumentos.as_slice() {
                    [Valor::Caractere(valor)] => Ok(Valor::Booleano(valor.is_whitespace())),
                    _ => Err(self.erro("eh_espaco espera um caractere.", intervalo)),
                },
                "eh_alfabetico" => match argumentos.as_slice() {
                    [Valor::Caractere(valor)] => Ok(Valor::Booleano(valor.is_alphabetic())),
                    _ => Err(self.erro("eh_alfabetico espera um caractere.", intervalo)),
                },
                "eh_digito_ascii" => match argumentos.as_slice() {
                    [Valor::Caractere(valor)] => Ok(Valor::Booleano(valor.is_ascii_digit())),
                    _ => Err(self.erro("eh_digito_ascii espera um caractere.", intervalo)),
                },
                "car_para_texto" => match argumentos.as_slice() {
                    [Valor::Caractere(valor)] => Ok(Valor::Texto(valor.to_string())),
                    _ => Err(self.erro("car_para_texto espera um caractere.", intervalo)),
                },
                "juntar_caracteres" => match argumentos.as_slice() {
                    [Valor::Lista(valores)] => {
                        let mut texto = String::new();
                        for valor in valores {
                            if let Valor::Caractere(caractere) = valor {
                                texto.push(*caractere);
                            } else {
                                return Err(self.erro(
                                    "juntar_caracteres recebeu um item que nao e caractere.",
                                    intervalo,
                                ));
                            }
                        }
                        Ok(Valor::Texto(texto))
                    }
                    _ => Err(self.erro(
                        "juntar_caracteres espera uma lista de caracteres.",
                        intervalo,
                    )),
                },
                "comeca_com" => match argumentos.as_slice() {
                    [Valor::Texto(valor), Valor::Texto(prefixo)] => {
                        Ok(Valor::Booleano(valor.starts_with(prefixo)))
                    }
                    _ => Err(self.erro("comeca_com espera dois textos.", intervalo)),
                },
                "remover_prefixo" => match argumentos.as_slice() {
                    [Valor::Texto(valor), Valor::Texto(prefixo)] => Ok(Valor::Texto(
                        valor.strip_prefix(prefixo).unwrap_or(valor).to_string(),
                    )),
                    _ => Err(self.erro("remover_prefixo espera dois textos.", intervalo)),
                },
                "contem_texto" => match argumentos.as_slice() {
                    [Valor::Texto(valor), Valor::Texto(procurado)] => {
                        Ok(Valor::Booleano(valor.contains(procurado)))
                    }
                    _ => Err(self.erro("contem_texto espera dois textos.", intervalo)),
                },
                "substituir_texto" => match argumentos.as_slice() {
                    [
                        Valor::Texto(valor),
                        Valor::Texto(origem),
                        Valor::Texto(destino),
                    ] => Ok(Valor::Texto(valor.replace(origem, destino))),
                    _ => Err(self.erro("substituir_texto espera tres textos.", intervalo)),
                },
                "operar_i128" => match argumentos.as_slice() {
                    [
                        Valor::Texto(esquerda),
                        Valor::Texto(operador),
                        Valor::Texto(direita),
                    ] => {
                        let a = esquerda.parse::<i128>();
                        let b = direita.parse::<i128>();
                        let resultado = match (a, b) {
                            (Ok(a), Ok(b)) => match operador.as_str() {
                                "+" => a.checked_add(b),
                                "-" => a.checked_sub(b),
                                "*" => a.checked_mul(b),
                                "/" if b != 0 => a.checked_div(b),
                                "%" if b != 0 => a.checked_rem(b),
                                _ => None,
                            },
                            _ => None,
                        };
                        let mut campos = HashMap::new();
                        campos.insert("ok".to_string(), Valor::Booleano(resultado.is_some()));
                        campos.insert(
                            "valor".to_string(),
                            Valor::Texto(resultado.map(|v| v.to_string()).unwrap_or_default()),
                        );
                        Ok(Valor::Estrutura {
                            tipo: "ResultadoInteiro".to_string(),
                            campos,
                        })
                    }
                    _ => Err(self.erro(
                        "operar_i128 espera dois inteiros em texto e um operador.",
                        intervalo,
                    )),
                },
                "comparar_i128" => match argumentos.as_slice() {
                    [
                        Valor::Texto(esquerda),
                        Valor::Texto(operador),
                        Valor::Texto(direita),
                    ] => {
                        let a = esquerda.parse::<i128>();
                        let b = direita.parse::<i128>();
                        match (a, b) {
                            (Ok(a), Ok(b)) => match operador.as_str() {
                                "==" => Ok(Valor::Booleano(a == b)),
                                "!=" => Ok(Valor::Booleano(a != b)),
                                "<" => Ok(Valor::Booleano(a < b)),
                                ">" => Ok(Valor::Booleano(a > b)),
                                "<=" => Ok(Valor::Booleano(a <= b)),
                                ">=" => Ok(Valor::Booleano(a >= b)),
                                _ => Err(self
                                    .erro("Operador de comparacao inteira invalido.", intervalo)),
                            },
                            _ => Err(self.erro("Operando inteiro invalido.", intervalo)),
                        }
                    }
                    _ => Err(self.erro(
                        "comparar_i128 espera dois inteiros em texto e um operador.",
                        intervalo,
                    )),
                },
                "converter_i128" => match argumentos.as_slice() {
                    [Valor::Texto(valor)] => {
                        let convertido = valor.parse::<i128>();
                        let mut campos = HashMap::new();
                        campos.insert("ok".to_string(), Valor::Booleano(convertido.is_ok()));
                        campos.insert(
                            "valor".to_string(),
                            Valor::Texto(convertido.map(|v| v.to_string()).unwrap_or_default()),
                        );
                        Ok(Valor::Estrutura {
                            tipo: "ResultadoInteiro".to_string(),
                            campos,
                        })
                    }
                    _ => Err(self.erro("converter_i128 espera um texto.", intervalo)),
                },
                "arquivo_existe" => match argumentos.as_slice() {
                    [Valor::Texto(caminho)] => Ok(Valor::Booleano(Path::new(caminho).is_file())),
                    _ => Err(self.erro("arquivo_existe espera um caminho texto.", intervalo)),
                },
                "diretorio_de" => match argumentos.as_slice() {
                    [Valor::Texto(caminho)] => {
                        let diretorio = Path::new(caminho)
                            .parent()
                            .unwrap_or_else(|| Path::new("."));
                        Ok(Valor::Texto(diretorio.to_string_lossy().into_owned()))
                    }
                    _ => Err(self.erro("diretorio_de espera um caminho texto.", intervalo)),
                },
                "juntar_caminho" => match argumentos.as_slice() {
                    [Valor::Texto(diretorio), Valor::Texto(parte)] => Ok(Valor::Texto(
                        Path::new(diretorio)
                            .join(parte)
                            .to_string_lossy()
                            .into_owned(),
                    )),
                    _ => Err(self.erro("juntar_caminho espera dois textos.", intervalo)),
                },
                "caminho_canonico" => match argumentos.as_slice() {
                    [Valor::Texto(caminho)] => Ok(Valor::Texto(
                        Path::new(caminho)
                            .canonicalize()
                            .map(|valor| valor.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                    )),
                    _ => Err(self.erro("caminho_canonico espera um caminho texto.", intervalo)),
                },
                "caminho_dentro_de" => match argumentos.as_slice() {
                    [Valor::Texto(raiz), Valor::Texto(caminho)] => {
                        let raiz = Path::new(raiz).canonicalize();
                        let caminho = Path::new(caminho).canonicalize();
                        let dentro = match (raiz, caminho) {
                            (Ok(raiz), Ok(caminho)) => caminho.starts_with(&raiz),
                            _ => false,
                        };
                        Ok(Valor::Booleano(dentro))
                    }
                    _ => Err(self.erro("caminho_dentro_de espera dois caminhos texto.", intervalo)),
                },
                "texto_de_d64" => match argumentos.as_slice() {
                    [Valor::Decimal(valor)] => Ok(Valor::Texto(valor.to_string())),
                    _ => Err(self.erro("texto_de_d64 espera um decimal.", intervalo)),
                },
                "converter_d64" => match argumentos.as_slice() {
                    [Valor::Texto(valor)] => {
                        let convertido = valor.parse::<f64>();
                        let ok = convertido.is_ok();
                        let numero = convertido.unwrap_or(0.0);
                        let mut campos = HashMap::new();
                        campos.insert("ok".to_string(), Valor::Booleano(ok));
                        campos.insert("valor".to_string(), Valor::Decimal(numero));
                        campos.insert(
                            "finito".to_string(),
                            Valor::Booleano(ok && numero.is_finite()),
                        );
                        Ok(Valor::Estrutura {
                            tipo: "ResultadoDecimal".to_string(),
                            campos,
                        })
                    }
                    _ => Err(self.erro("converter_d64 espera um texto.", intervalo)),
                },
                _ => Err(self.erro("Intrinseco de runtime nao reconhecido.", intervalo)),
            };
        }
        if nome == "argumentos_cli" {
            return Ok(Valor::Lista(
                self.argumentos.iter().cloned().map(Valor::Texto).collect(),
            ));
        }
        if nome == "exibir"
            || nome == "mostrar"
            || nome == "escrever"
            || nome == "emitir"
            || nome == "saida"
        {
            let valor = argumentos.first().cloned().unwrap_or(Valor::Vazio);
            self.saida.push_str(&valor.to_string());
            self.saida.push('\n');
            println!("{valor}");
            return Ok(Valor::Vazio);
        }
        let nome_resolvido = self
            .importacoes
            .get(&(self.modulo_atual.clone(), nome.to_string()))
            .or_else(|| self.importacoes.get(&(None, nome.to_string())))
            .map(String::as_str)
            .unwrap_or(nome);
        let nome_no_modulo = self
            .modulo_atual
            .as_ref()
            .map(|modulo| format!("{modulo}.{nome_resolvido}"));
        let nome_registrado = if let Some(nome_no_modulo) = nome_no_modulo
            && self.funcoes.contains_key(&nome_no_modulo)
        {
            Some(nome_no_modulo)
        } else if self.funcoes.contains_key(nome_resolvido) {
            Some(nome_resolvido.to_string())
        } else {
            let sufixo = format!(".{nome_resolvido}");
            let mut correspondencias = self
                .funcoes
                .keys()
                .filter(|nome_registrado| nome_registrado.ends_with(&sufixo));
            let primeira = correspondencias.next().cloned();
            if correspondencias.next().is_some() {
                None
            } else {
                primeira
            }
        }
        .ok_or_else(|| {
            self.erro(
                format!("Funcao '{nome}' nao encontrada ou ambigua entre modulos."),
                intervalo,
            )
        })?;
        let registrada = self
            .funcoes
            .get(&nome_registrado)
            .cloned()
            .ok_or_else(|| self.erro("Registro de funcao inconsistente.", intervalo))?;
        if argumentos.len() != registrada.funcao.parametros.len() {
            return Err(self.erro(
                format!(
                    "Funcao '{nome}' espera {} argumento(s), recebeu {}.",
                    registrada.funcao.parametros.len(),
                    argumentos.len()
                ),
                intervalo,
            ));
        }
        if self.profundidade >= LIMITE_RECURSAO {
            return Err(self.erro("Limite de recursao excedido.", intervalo));
        }
        self.profundidade += 1;
        self.abrir_escopo();
        let retorno_anterior = std::mem::replace(&mut self.retorno, Valor::Vazio);
        let modulo_anterior = self.modulo_atual.clone();
        self.modulo_atual = nome_registrado
            .rsplit_once('.')
            .map(|(modulo, _)| modulo.to_string());
        let execucao = (|| {
            for (parametro, valor) in registrada.funcao.parametros.iter().zip(argumentos) {
                self.declarar(parametro.nome.clone(), valor, false, parametro.intervalo)?;
            }
            self.executar_bloco(&registrada.funcao.corpo)
        })();
        self.modulo_atual = modulo_anterior;
        let resultado = std::mem::replace(&mut self.retorno, retorno_anterior);
        self.fechar_escopo();
        self.profundidade -= 1;
        let fluxo = execucao?;
        if fluxo == Fluxo::Parar || fluxo == Fluxo::Continuar {
            return Err(self.erro("Controle de laco escapou de uma funcao.", intervalo));
        }
        Ok(resultado)
    }

    fn nome_chamada(&self, expressao: &Expressao) -> Result<String, ErroExecucao> {
        match &expressao.tipo {
            ExpressaoTipo::Identificador(n) => Ok(n.clone()),
            ExpressaoTipo::AcessoMembro { objeto, membro } => {
                let prefixo = self.nome_chamada(objeto)?;
                Ok(format!("{prefixo}.{membro}"))
            }
            _ => Err(self.erro(
                format!(
                    "Alvo de chamada invalido no modulo '{}', tipo de expressao {:?}.",
                    self.modulo_atual.as_deref().unwrap_or("raiz"),
                    expressao.tipo
                ),
                expressao.intervalo,
            )),
        }
    }

    fn atribuir(
        &mut self,
        alvo: &Expressao,
        valor: Valor,
        intervalo: Intervalo,
    ) -> Result<(), ErroExecucao> {
        let (mut nome, caminho) = self.caminho_alvo(alvo, intervalo)?;
        if !self
            .escopos
            .iter()
            .rev()
            .any(|escopo| escopo.contains_key(&nome))
            && let Some(modulo) = &self.modulo_atual
        {
            let qualificado = format!("{modulo}.{nome}");
            if self
                .escopos
                .iter()
                .rev()
                .any(|escopo| escopo.contains_key(&qualificado))
            {
                nome = qualificado;
            }
        }
        if caminho.len() == 1
            && let SegmentoAcesso::Campo(campo) = &caminho[0]
        {
            let qualificado = format!("{nome}.{campo}");
            for indice in (0..self.escopos.len()).rev() {
                if self.escopos[indice].contains_key(&qualificado) {
                    if self.constantes[indice]
                        .get(&qualificado)
                        .copied()
                        .unwrap_or(false)
                    {
                        return Err(self.erro(
                            format!("Nao e permitido alterar a constante '{qualificado}'."),
                            intervalo,
                        ));
                    }
                    self.escopos[indice].insert(qualificado, valor);
                    return Ok(());
                }
            }
        }
        for indice in (0..self.escopos.len()).rev() {
            if self.escopos[indice].contains_key(&nome) {
                if self.constantes[indice].get(&nome).copied().unwrap_or(false) {
                    return Err(self.erro(
                        format!("Nao e permitido alterar a constante '{nome}'."),
                        intervalo,
                    ));
                }
                let resultado = Self::alterar_valor(
                    self.escopos[indice].get_mut(&nome).unwrap(),
                    &caminho,
                    valor,
                );
                return resultado.map_err(|mensagem| self.erro(mensagem, intervalo));
            }
        }
        Err(self.erro(format!("Variavel '{nome}' nao declarada."), intervalo))
    }

    fn caminho_alvo(
        &mut self,
        expressao: &Expressao,
        intervalo: Intervalo,
    ) -> Result<(String, Vec<SegmentoAcesso>), ErroExecucao> {
        match &expressao.tipo {
            ExpressaoTipo::Identificador(nome) => Ok((nome.clone(), Vec::new())),
            ExpressaoTipo::AcessoMembro { objeto, membro } => {
                let (nome, mut caminho) = self.caminho_alvo(objeto, intervalo)?;
                caminho.push(SegmentoAcesso::Campo(membro.clone()));
                Ok((nome, caminho))
            }
            ExpressaoTipo::AcessoIndice { objeto, indice } => {
                let (nome, mut caminho) = self.caminho_alvo(objeto, intervalo)?;
                let valor_indice = self.avaliar(indice)?;
                caminho.push(SegmentoAcesso::Indice(
                    self.como_indice(valor_indice, intervalo)?,
                ));
                Ok((nome, caminho))
            }
            _ => Err(self.erro("Alvo de atribuicao nao suportado.", intervalo)),
        }
    }

    fn alterar_valor(
        valor: &mut Valor,
        caminho: &[SegmentoAcesso],
        novo: Valor,
    ) -> Result<(), String> {
        let Some((segmento, restante)) = caminho.split_first() else {
            *valor = novo;
            return Ok(());
        };
        match (segmento, valor) {
            (SegmentoAcesso::Campo(nome), Valor::Estrutura { campos, .. }) => {
                let campo = campos
                    .get_mut(nome)
                    .ok_or_else(|| format!("Campo '{nome}' nao encontrado."))?;
                Self::alterar_valor(campo, restante, novo)
            }
            (SegmentoAcesso::Indice(indice), Valor::Lista(itens)) => {
                let item = itens
                    .get_mut(*indice)
                    .ok_or_else(|| format!("Indice {indice} fora dos limites."))?;
                Self::alterar_valor(item, restante, novo)
            }
            (SegmentoAcesso::Campo(nome), _) => {
                Err(format!("Acesso ao campo '{nome}' exige uma estrutura."))
            }
            (SegmentoAcesso::Indice(_), _) => Err("Acesso por indice exige uma lista.".to_string()),
        }
    }

    fn declarar_qualificado(
        &mut self,
        nome: String,
        valor: Valor,
        constante: bool,
        intervalo: Intervalo,
    ) -> Result<(), ErroExecucao> {
        let escopo = self.escopos.first_mut().ok_or_else(|| ErroExecucao {
            mensagem: "Escopo global ausente.".into(),
            intervalo,
        })?;
        if escopo.contains_key(&nome) {
            return Err(ErroExecucao {
                mensagem: format!("'{nome}' ja declarado no modulo."),
                intervalo,
            });
        }
        escopo.insert(nome.clone(), valor);
        self.constantes
            .first_mut()
            .ok_or_else(|| ErroExecucao {
                mensagem: "Tabela global de constantes ausente.".into(),
                intervalo,
            })?
            .insert(nome, constante);
        Ok(())
    }

    fn declarar(
        &mut self,
        nome: String,
        valor: Valor,
        constante: bool,
        intervalo: Intervalo,
    ) -> Result<(), ErroExecucao> {
        let escopo = self.escopos.last_mut().ok_or_else(|| ErroExecucao {
            mensagem: "Escopo ausente.".into(),
            intervalo,
        })?;
        if escopo.contains_key(&nome) {
            return Err(ErroExecucao {
                mensagem: format!("'{nome}' ja declarado neste escopo."),
                intervalo,
            });
        }
        escopo.insert(nome.clone(), valor);
        self.constantes.last_mut().unwrap().insert(nome, constante);
        Ok(())
    }
    fn buscar(&self, nome: &str) -> Option<&Valor> {
        self.escopos
            .iter()
            .rev()
            .find_map(|escopo| escopo.get(nome))
            .or_else(|| {
                self.modulo_atual.as_ref().and_then(|modulo| {
                    let qualificado = format!("{modulo}.{nome}");
                    self.escopos
                        .iter()
                        .rev()
                        .find_map(|escopo| escopo.get(&qualificado))
                })
            })
    }
    fn abrir_escopo(&mut self) {
        self.escopos.push(HashMap::new());
        self.constantes.push(HashMap::new());
    }
    fn fechar_escopo(&mut self) {
        if self.escopos.len() > 1 {
            self.escopos.pop();
            self.constantes.pop();
        }
    }
    fn passo(&mut self, intervalo: Intervalo) -> Result<(), ErroExecucao> {
        self.passos += 1;
        if self.passos > LIMITE_PASSOS {
            return Err(self.erro("Limite de execucao excedido.", intervalo));
        }
        Ok(())
    }
    fn como_booleano(&self, v: Valor, i: Intervalo) -> Result<bool, ErroExecucao> {
        if let Valor::Booleano(b) = v {
            Ok(b)
        } else {
            Err(self.erro("Condicao precisa ser booleano.", i))
        }
    }
    fn como_indice(&self, v: Valor, i: Intervalo) -> Result<usize, ErroExecucao> {
        if let Valor::Inteiro(n) = v {
            usize::try_from(n).map_err(|_| self.erro("Indice negativo ou grande demais.", i))
        } else {
            Err(self.erro("Indice precisa ser inteiro.", i))
        }
    }
    fn como_texto(&self, v: Valor, i: Intervalo) -> Result<String, ErroExecucao> {
        if let Valor::Texto(s) = v {
            Ok(s)
        } else {
            Err(self.erro("Caminho de arquivo precisa ser texto.", i))
        }
    }
}

trait IntervaloInstrucao {
    fn intervalo(&self) -> Intervalo;
}
impl IntervaloInstrucao for Instrucao {
    fn intervalo(&self) -> Intervalo {
        match self {
            Self::Declaracao(d) => match d {
                Declaracao::Variavel(v) => v.intervalo,
                Declaracao::Constante(v) => v.intervalo,
                Declaracao::Funcao(v) => v.intervalo,
                Declaracao::Modulo(v) => v.intervalo,
                Declaracao::Estrutura(v) => v.intervalo,
                Declaracao::Enumeracao(v) => v.intervalo,
                Declaracao::Importacao(v) => v.intervalo,
            },
            Self::Atribuicao(v) => v.intervalo,
            Self::Retorno(v) => v.intervalo,
            Self::Exibicao(v) => v.intervalo,
            Self::EscritaArquivo(v) => v.intervalo,
            Self::Condicional(v) => v.intervalo,
            Self::Enquanto(v) => v.intervalo,
            Self::Para(v) => v.intervalo,
            Self::Combinar(v) => v.intervalo,
            Self::Parar(v) | Self::Continuar(v) => *v,
            Self::Bloco(v) => v.intervalo,
            Self::Expressao(v) => v.intervalo,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn executar(codigo: &str) -> Result<ResultadoExecucao, ErroExecucao> {
        let programa = crate::parser::analisar(codigo).map_err(|erro| ErroExecucao {
            mensagem: erro.to_string(),
            intervalo: Intervalo::vazio(Posicao::default()),
        })?;
        Interpretador::executar(&programa, Vec::new())
    }

    #[test]
    fn intrinsecos_textuais_preservam_unicode_e_utf8() {
        let mut interpretador = Interpretador::novo(Vec::new());
        let intervalo = Intervalo::default();

        assert_eq!(
            interpretador
                .chamar(
                    "caracteres_texto",
                    vec![Valor::Texto("ação".to_string())],
                    intervalo,
                )
                .unwrap(),
            Valor::Lista("ação".chars().map(Valor::Caractere).collect::<Vec<_>>())
        );
        assert_eq!(
            interpretador
                .chamar("eh_alfabetico", vec![Valor::Caractere('ç')], intervalo)
                .unwrap(),
            Valor::Booleano(true)
        );
        assert_eq!(
            interpretador
                .chamar("eh_espaco", vec![Valor::Caractere('\u{2003}')], intervalo)
                .unwrap(),
            Valor::Booleano(true)
        );
        assert_eq!(
            interpretador
                .chamar("tamanho_bytes_car", vec![Valor::Caractere('ç')], intervalo)
                .unwrap(),
            Valor::Inteiro(2)
        );
        assert_eq!(
            interpretador
                .chamar(
                    "juntar_caracteres",
                    vec![Valor::Lista(vec![
                        Valor::Caractere('N'),
                        Valor::Caractere('é'),
                    ])],
                    intervalo,
                )
                .unwrap(),
            Valor::Texto("Né".to_string())
        );
    }

    #[test]
    fn intrinsecos_textuais_validam_conversoes_numericas() {
        let mut interpretador = Interpretador::novo(Vec::new());
        let intervalo = Intervalo::default();

        let inteiro = interpretador
            .chamar(
                "converter_i128",
                vec![Valor::Texto(
                    "170141183460469231731687303715884105727".to_string(),
                )],
                intervalo,
            )
            .unwrap();
        let Valor::Estrutura { campos, .. } = inteiro else {
            panic!("converter_i128 deve retornar ResultadoInteiro");
        };
        assert_eq!(campos.get("ok"), Some(&Valor::Booleano(true)));

        let decimal = interpretador
            .chamar(
                "converter_d64",
                vec![Valor::Texto("1.25".to_string())],
                intervalo,
            )
            .unwrap();
        let Valor::Estrutura { campos, .. } = decimal else {
            panic!("converter_d64 deve retornar ResultadoDecimal");
        };
        assert_eq!(campos.get("ok"), Some(&Valor::Booleano(true)));
        assert_eq!(campos.get("finito"), Some(&Valor::Booleano(true)));
        assert_eq!(campos.get("valor"), Some(&Valor::Decimal(1.25)));
    }

    #[test]
    fn executa_variaveis_expressoes_e_exibicao() {
        let resultado = executar("var total: i32 = 2 + 3; exibir(total * 2);").unwrap();
        assert_eq!(resultado.saida, "10\n");
    }

    #[test]
    fn concatena_listas_homogeneas() {
        let codigo = "funcao principal(): { variavel a: lista_i32 = [1]; variavel b: lista_i32 = [2]; variavel c: lista_i32 = a + b; exibir(c[1]); };";
        let resultado = executar(codigo).unwrap();
        assert_eq!(resultado.saida, "2\n");
    }

    #[test]
    fn executa_funcao_com_parametros_e_retorno() {
        let resultado = executar(
            "funcao somar(a: i32, b: i32) -> i32: { retornar a + b; }; exibir(somar(7, 8));",
        )
        .unwrap();
        assert_eq!(resultado.saida, "15\n");
    }

    #[test]
    fn executa_condicional_e_laco() {
        let codigo = "var contador: i32 = 0; enquanto (contador < 3): { contador = contador + 1; }; se (contador == 3): { exibir(contador); };";
        let resultado = executar(codigo).unwrap();
        assert_eq!(resultado.saida, "3\n");
    }

    #[test]
    fn executa_listas_e_iteracao() {
        let codigo =
            "var numeros: lista_i32 = [1, 2, 3]; para (numero em numeros): { exibir(numero); };";
        let resultado = executar(codigo).unwrap();
        assert_eq!(resultado.saida, "1\n2\n3\n");
    }

    #[test]
    fn executa_funcao_principal_automaticamente() {
        let resultado = executar("funcao principal(): { exibir(42); };").unwrap();
        assert_eq!(resultado.saida, "42\n");
    }

    #[test]
    fn executa_chamada_recursiva() {
        let codigo = "funcao fatorial(n: i32) -> i32: { se (n <= 1): { retornar 1; }; senao: { retornar n * fatorial(n - 1); }; }; funcao principal(): { exibir(fatorial(5)); };";
        let resultado = executar(codigo).unwrap();
        assert_eq!(resultado.saida, "120\n");
    }

    #[test]
    fn executa_funcao_importada_de_modulo_local() {
        let codigo = "modulo matematica: { publico funcao dobro(x: i32) -> i32: { retornar x * 2; }; }; importar matematica(dobro); funcao principal(): { exibir(dobro(21)); };";
        let resultado = executar(codigo).unwrap();
        assert_eq!(resultado.saida, "42\n");
    }

    #[test]
    fn executa_variavel_qualificada_de_modulo() {
        let codigo = "modulo dados: { publico variavel contador: i32 = 1; }; funcao principal(): { dados.contador = dados.contador + 2; exibir(dados.contador); };";
        let resultado = executar(codigo).unwrap();
        assert_eq!(resultado.saida, "3\n");
    }

    #[test]
    fn executa_atribuicoes_em_campos_e_indices() {
        let codigo = "estrutura Caixa: { valor: i32; }; funcao principal(): { var caixa: Caixa = Caixa(valor = 1); var numeros: lista_i32 = [2, 3]; caixa.valor = 8; numeros[1] = 9; exibir(caixa.valor + numeros[1]); };";
        let resultado = executar(codigo).unwrap();
        assert_eq!(resultado.saida, "17\n");
    }

    #[test]
    fn executa_leitura_e_escrita_de_arquivo() {
        let caminho = std::env::temp_dir().join(format!("nebula-v0-{}.txt", std::process::id()));
        let codigo = format!(
            "[escrita](\"{}\", \"conteudo\"); var conteudo_lido: texto = [leitura](\"{}\"); exibir(conteudo_lido);",
            caminho.display(),
            caminho.display()
        );
        let resultado = executar(&codigo).unwrap();
        assert_eq!(resultado.saida, "conteudo\n");
        std::fs::remove_file(caminho).unwrap();
    }

    #[test]
    fn rejeita_divisao_por_zero() {
        let resultado = executar("var valor: i32 = 10 / 0; exibir(valor);");
        assert!(resultado.is_err());
    }
}
