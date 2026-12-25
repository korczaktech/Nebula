//! Analise semantica da Fase 1 do Nebula.

use crate::ast::*;
use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErroSemantico {
    pub codigo: &'static str,
    pub mensagem: String,
    pub intervalo: Intervalo,
}

impl fmt::Display for ErroSemantico {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} na linha {}, coluna {}",
            self.codigo, self.mensagem, self.intervalo.inicio.linha, self.intervalo.inicio.coluna
        )
    }
}

impl std::error::Error for ErroSemantico {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TipoSimboloImportado {
    Funcao {
        parametros: Vec<Tipo>,
        retorno: Tipo,
    },
    Variavel {
        tipo: Tipo,
        constante: bool,
    },
    Estrutura {
        campos: HashMap<String, Tipo>,
    },
    Enumeracao {
        variantes: Vec<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportacaoResolvida {
    pub biblioteca: String,
    pub recurso: String,
    pub simbolo: TipoSimboloImportado,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultadoSemantico {
    pub erros: Vec<ErroSemantico>,
}

impl ResultadoSemantico {
    pub fn valido(&self) -> bool {
        self.erros.is_empty()
    }
}

#[derive(Clone, Debug)]
enum Simbolo {
    Variavel {
        tipo: Tipo,
        constante: bool,
    },
    Funcao {
        parametros: Vec<Tipo>,
        retorno: Option<Tipo>,
        externa: bool,
    },
    Estrutura {
        campos: HashMap<String, Tipo>,
    },
    Enumeracao {
        variantes: HashSet<String>,
    },
    Modulo {
        exportacoes: HashMap<String, Simbolo>,
    },
}

#[derive(Default)]
struct Analisador {
    escopos: Vec<HashMap<String, Simbolo>>,
    erros: Vec<ErroSemantico>,
    retorno_atual: Option<Tipo>,
    dentro_funcao: bool,
    profundidade_lacos: usize,
    inicializando: HashSet<String>,
    importacoes_resolvidas: HashMap<(String, String), Simbolo>,
}

pub fn analisar(programa: &Programa) -> ResultadoSemantico {
    analisar_com_importacoes(programa, &[])
}

pub fn analisar_com_importacoes(
    programa: &Programa,
    importacoes: &[ImportacaoResolvida],
) -> ResultadoSemantico {
    let mut analisador = Analisador::default();
    for importacao in importacoes {
        let simbolo = match &importacao.simbolo {
            TipoSimboloImportado::Funcao {
                parametros,
                retorno,
            } => Simbolo::Funcao {
                parametros: parametros.clone(),
                retorno: Some(retorno.clone()),
                externa: false,
            },
            TipoSimboloImportado::Variavel { tipo, constante } => Simbolo::Variavel {
                tipo: tipo.clone(),
                constante: *constante,
            },
            TipoSimboloImportado::Estrutura { campos } => Simbolo::Estrutura {
                campos: campos.clone(),
            },
            TipoSimboloImportado::Enumeracao { variantes } => Simbolo::Enumeracao {
                variantes: variantes.iter().cloned().collect(),
            },
        };
        analisador.importacoes_resolvidas.insert(
            (importacao.biblioteca.clone(), importacao.recurso.clone()),
            simbolo,
        );
    }
    analisador.escopos.push(HashMap::new());
    analisador.predeclarar(&programa.itens);
    analisador.analisar_itens(&programa.itens, false);
    ResultadoSemantico {
        erros: analisador.erros,
    }
}

impl Analisador {
    fn erro(&mut self, codigo: &'static str, mensagem: impl Into<String>, intervalo: Intervalo) {
        self.erros.push(ErroSemantico {
            codigo,
            mensagem: mensagem.into(),
            intervalo,
        });
    }

    fn declarar(&mut self, nome: &str, simbolo: Simbolo, intervalo: Intervalo) {
        let duplicado = self
            .escopos
            .last()
            .is_some_and(|escopo| escopo.contains_key(nome));
        if duplicado {
            self.erro(
                "SEM001",
                format!("'{nome}' ja foi declarado neste escopo."),
                intervalo,
            );
        } else {
            self.escopos
                .last_mut()
                .expect("escopo global existente")
                .insert(nome.to_string(), simbolo);
        }
    }

    fn buscar(&self, nome: &str) -> Option<&Simbolo> {
        self.escopos
            .iter()
            .rev()
            .find_map(|escopo| escopo.get(nome))
    }

    fn predeclarar(&mut self, itens: &[Item]) {
        for item in itens {
            let Item::Declaracao(Declaracao::Modulo(modulo)) = item else {
                continue;
            };
            let mut exportacoes = HashMap::new();
            for item_modulo in &modulo.itens {
                let Item::Declaracao(declaracao) = item_modulo else {
                    continue;
                };
                if let Some((nome, simbolo, visibilidade, intervalo)) =
                    Self::simbolo_declaracao(declaracao)
                    && visibilidade == Visibilidade::Publica
                    && exportacoes.insert(nome.clone(), simbolo).is_some()
                {
                    self.erro(
                        "SEM001",
                        format!(
                            "'{nome}' foi exportado mais de uma vez pelo modulo '{}'.",
                            modulo.nome
                        ),
                        intervalo,
                    );
                }
            }
            self.declarar(
                &modulo.nome,
                Simbolo::Modulo { exportacoes },
                modulo.intervalo,
            );
        }

        for item in itens {
            let Item::Declaracao(declaracao) = item else {
                continue;
            };
            match declaracao {
                Declaracao::Importacao(importacao) => {
                    let simbolo_importado = match self.buscar(&importacao.biblioteca).cloned() {
                        Some(Simbolo::Modulo { exportacoes }) => {
                            match exportacoes.get(&importacao.recurso).cloned() {
                                Some(simbolo) => Some(simbolo),
                                None => {
                                    self.erro(
                                        "SEM091",
                                        format!(
                                            "O recurso '{}' nao existe ou nao e publico no modulo '{}'.",
                                            importacao.recurso, importacao.biblioteca
                                        ),
                                        importacao.intervalo,
                                    );
                                    None
                                }
                            }
                        }
                        Some(_) => {
                            self.erro(
                                "SEM092",
                                format!("'{}' nao e um modulo importavel.", importacao.biblioteca),
                                importacao.intervalo,
                            );
                            None
                        }
                        None => self
                            .importacoes_resolvidas
                            .get(&(importacao.biblioteca.clone(), importacao.recurso.clone()))
                            .cloned()
                            .or_else(|| {
                                Some(Simbolo::Funcao {
                                    parametros: Vec::new(),
                                    retorno: None,
                                    externa: true,
                                })
                            }),
                    };
                    if let Some(simbolo) = simbolo_importado {
                        self.declarar(&importacao.recurso, simbolo, importacao.intervalo);
                    }
                }
                Declaracao::Modulo(_) => {}
                Declaracao::Variavel(variavel) => {
                    self.declarar(
                        &variavel.nome,
                        Simbolo::Variavel {
                            tipo: variavel.tipo.clone(),
                            constante: false,
                        },
                        variavel.intervalo,
                    );
                }
                Declaracao::Constante(constante) => {
                    self.declarar(
                        &constante.nome,
                        Simbolo::Variavel {
                            tipo: constante.tipo.clone(),
                            constante: true,
                        },
                        constante.intervalo,
                    );
                }
                Declaracao::Funcao(funcao) => {
                    self.declarar(
                        &funcao.nome,
                        Simbolo::Funcao {
                            parametros: funcao.parametros.iter().map(|p| p.tipo.clone()).collect(),
                            retorno: Some(funcao.retorno.clone().unwrap_or(Tipo::Vazio)),
                            externa: false,
                        },
                        funcao.intervalo,
                    );
                }
                Declaracao::Estrutura(estrutura) => {
                    let campos = estrutura
                        .campos
                        .iter()
                        .map(|campo| (campo.nome.clone(), campo.tipo.clone()))
                        .collect();
                    self.declarar(
                        &estrutura.nome,
                        Simbolo::Estrutura { campos },
                        estrutura.intervalo,
                    );
                }
                Declaracao::Enumeracao(enumeracao) => {
                    let variantes = enumeracao
                        .variantes
                        .iter()
                        .map(|variante| variante.nome.clone())
                        .collect();
                    self.declarar(
                        &enumeracao.nome,
                        Simbolo::Enumeracao { variantes },
                        enumeracao.intervalo,
                    );
                }
            }
        }
    }

    fn simbolo_declaracao(
        declaracao: &Declaracao,
    ) -> Option<(String, Simbolo, Visibilidade, Intervalo)> {
        match declaracao {
            Declaracao::Variavel(variavel) => Some((
                variavel.nome.clone(),
                Simbolo::Variavel {
                    tipo: variavel.tipo.clone(),
                    constante: false,
                },
                variavel.modificadores.visibilidade,
                variavel.intervalo,
            )),
            Declaracao::Constante(constante) => Some((
                constante.nome.clone(),
                Simbolo::Variavel {
                    tipo: constante.tipo.clone(),
                    constante: true,
                },
                constante.modificadores.visibilidade,
                constante.intervalo,
            )),
            Declaracao::Funcao(funcao) => Some((
                funcao.nome.clone(),
                Simbolo::Funcao {
                    parametros: funcao.parametros.iter().map(|p| p.tipo.clone()).collect(),
                    retorno: Some(funcao.retorno.clone().unwrap_or(Tipo::Vazio)),
                    externa: false,
                },
                funcao.modificadores.visibilidade,
                funcao.intervalo,
            )),
            Declaracao::Estrutura(estrutura) => Some((
                estrutura.nome.clone(),
                Simbolo::Estrutura {
                    campos: estrutura
                        .campos
                        .iter()
                        .map(|campo| (campo.nome.clone(), campo.tipo.clone()))
                        .collect(),
                },
                estrutura.modificadores.visibilidade,
                estrutura.intervalo,
            )),
            Declaracao::Enumeracao(enumeracao) => Some((
                enumeracao.nome.clone(),
                Simbolo::Enumeracao {
                    variantes: enumeracao
                        .variantes
                        .iter()
                        .map(|variante| variante.nome.clone())
                        .collect(),
                },
                enumeracao.modificadores.visibilidade,
                enumeracao.intervalo,
            )),
            Declaracao::Importacao(_) | Declaracao::Modulo(_) => None,
        }
    }

    fn buscar_qualificado(&self, nome: &str) -> Option<Simbolo> {
        if let Some((modulo, recurso)) = nome.split_once('.') {
            return match self.buscar(modulo) {
                Some(Simbolo::Modulo { exportacoes }) => exportacoes.get(recurso).cloned(),
                _ => None,
            };
        }
        self.buscar(nome).cloned()
    }

    fn analisar_itens(&mut self, itens: &[Item], criar_escopo: bool) {
        if criar_escopo {
            self.escopos.push(HashMap::new());
        }
        for item in itens {
            match item {
                Item::Declaracao(d) => self.analisar_declaracao(d),
                Item::Instrucao(i) => {
                    self.analisar_instrucao(i);
                }
            }
        }
        if criar_escopo {
            let _ = self.escopos.pop();
        }
    }

    fn analisar_declaracao(&mut self, declaracao: &Declaracao) {
        match declaracao {
            Declaracao::Importacao(importacao) => {
                if let Some(simbolo) = self.buscar(&importacao.recurso).cloned() {
                    self.validar_simbolo_importado(&simbolo, importacao.intervalo);
                }
            }
            Declaracao::Modulo(modulo) => {
                self.escopos.push(HashMap::new());
                self.predeclarar(&modulo.itens);
                self.analisar_itens(&modulo.itens, false);
                let _ = self.escopos.pop();
            }
            Declaracao::Variavel(v) => {
                self.validar_tipo(&v.tipo, v.intervalo);
                self.inicializando.insert(v.nome.clone());
                let encontrado = self.tipo_expressao(&v.inicializador, Some(&v.tipo));
                self.inicializando.remove(&v.nome);
                if let Some(tipo) = encontrado {
                    self.exigir_compativel(&v.tipo, &tipo, v.inicializador.intervalo);
                }
            }
            Declaracao::Constante(c) => {
                self.validar_tipo(&c.tipo, c.intervalo);
                self.inicializando.insert(c.nome.clone());
                let encontrado = self.tipo_expressao(&c.valor, Some(&c.tipo));
                self.inicializando.remove(&c.nome);
                if let Some(tipo) = encontrado {
                    self.exigir_compativel(&c.tipo, &tipo, c.valor.intervalo);
                }
                if !self.eh_constante_semantica(&c.valor) {
                    self.erro(
                        "SEM021",
                        "O inicializador de uma constante deve ser uma expressao constante.",
                        c.valor.intervalo,
                    );
                }
            }
            Declaracao::Estrutura(e) => {
                let mut nomes = HashSet::new();
                for campo in &e.campos {
                    if !nomes.insert(campo.nome.as_str()) {
                        self.erro(
                            "SEM018",
                            format!(
                                "Campo '{}' declarado mais de uma vez em '{}'.",
                                campo.nome, e.nome
                            ),
                            campo.intervalo,
                        );
                    }
                    self.validar_tipo(&campo.tipo, campo.intervalo);
                }
            }
            Declaracao::Enumeracao(e) => {
                let mut nomes = HashSet::new();
                for variante in &e.variantes {
                    if !nomes.insert(variante.nome.as_str()) {
                        self.erro(
                            "SEM019",
                            format!(
                                "Variante '{}' duplicada na enumeracao '{}'.",
                                variante.nome, e.nome
                            ),
                            variante.intervalo,
                        );
                    }
                }
            }
            Declaracao::Funcao(f) => self.analisar_funcao(f),
        }
    }

    fn analisar_funcao(&mut self, funcao: &Funcao) {
        let retorno = funcao.retorno.clone().unwrap_or(Tipo::Vazio);
        if retorno != Tipo::Vazio {
            self.validar_tipo(&retorno, funcao.intervalo);
        }
        let retorno_anterior = self.retorno_atual.replace(retorno.clone());
        let funcao_anterior = self.dentro_funcao;
        self.dentro_funcao = true;
        self.escopos.push(HashMap::new());
        for parametro in &funcao.parametros {
            self.validar_tipo(&parametro.tipo, parametro.intervalo);
            self.declarar(
                &parametro.nome,
                Simbolo::Variavel {
                    tipo: parametro.tipo.clone(),
                    constante: false,
                },
                parametro.intervalo,
            );
        }
        let retorna = self.analisar_bloco(&funcao.corpo, false);
        if retorno != Tipo::Vazio && !retorna {
            self.erro(
                "SEM030",
                format!(
                    "A funcao '{}' pode terminar sem retornar {retorno}.",
                    funcao.nome
                ),
                funcao.corpo.intervalo,
            );
        }
        let _ = self.escopos.pop();
        self.dentro_funcao = funcao_anterior;
        self.retorno_atual = retorno_anterior;
    }

    fn analisar_bloco(&mut self, bloco: &Bloco, novo_escopo: bool) -> bool {
        if novo_escopo {
            self.escopos.push(HashMap::new());
        }
        let mut retorna = false;
        for instrucao in &bloco.instrucoes {
            let fluxo = self.analisar_instrucao(instrucao);
            if !retorna {
                retorna = fluxo;
            }
        }
        if novo_escopo {
            let _ = self.escopos.pop();
        }
        retorna
    }

    fn analisar_instrucao(&mut self, instrucao: &Instrucao) -> bool {
        match instrucao {
            Instrucao::Declaracao(d) => {
                match d {
                    Declaracao::Variavel(v) => {
                        self.validar_tipo(&v.tipo, v.intervalo);
                        let tipo = self.tipo_expressao(&v.inicializador, Some(&v.tipo));
                        if let Some(tipo) = tipo {
                            self.exigir_compativel(&v.tipo, &tipo, v.inicializador.intervalo);
                        }
                        self.declarar(
                            &v.nome,
                            Simbolo::Variavel {
                                tipo: v.tipo.clone(),
                                constante: false,
                            },
                            v.intervalo,
                        );
                    }
                    Declaracao::Constante(c) => {
                        self.validar_tipo(&c.tipo, c.intervalo);
                        let tipo = self.tipo_expressao(&c.valor, Some(&c.tipo));
                        if let Some(tipo) = tipo {
                            self.exigir_compativel(&c.tipo, &tipo, c.valor.intervalo);
                        }
                        if !self.eh_constante_semantica(&c.valor) {
                            self.erro("SEM021", "O inicializador de uma constante deve ser uma expressao constante.", c.valor.intervalo);
                        }
                        self.declarar(
                            &c.nome,
                            Simbolo::Variavel {
                                tipo: c.tipo.clone(),
                                constante: true,
                            },
                            c.intervalo,
                        );
                    }
                    _ => self.erro(
                        "SEM002",
                        "Esta declaracao nao e permitida neste bloco.",
                        match d {
                            Declaracao::Modulo(x) => x.intervalo,
                            Declaracao::Funcao(x) => x.intervalo,
                            Declaracao::Estrutura(x) => x.intervalo,
                            Declaracao::Enumeracao(x) => x.intervalo,
                            Declaracao::Importacao(x) => x.intervalo,
                            _ => Intervalo::default(),
                        },
                    ),
                }
                false
            }
            Instrucao::Atribuicao(a) => {
                let destino = self.tipo_alvo(&a.alvo);
                let valor = self.tipo_expressao(&a.valor, destino.as_ref());
                if let (Some(destino), Some(valor)) = (destino, valor) {
                    self.exigir_compativel(&destino, &valor, a.valor.intervalo);
                }
                false
            }
            Instrucao::Retorno(r) => {
                if !self.dentro_funcao {
                    self.erro(
                        "SEM003",
                        "retornar so pode ser usado dentro de uma funcao.",
                        r.intervalo,
                    );
                    return true;
                }
                let esperado = self.retorno_atual.clone().unwrap_or(Tipo::Vazio);
                match (&r.valor, esperado) {
                    (None, Tipo::Vazio) => {}
                    (None, tipo) => self.erro(
                        "SEM031",
                        format!("Retorno ausente; a funcao exige {tipo}."),
                        r.intervalo,
                    ),
                    (Some(_), Tipo::Vazio) => self.erro(
                        "SEM032",
                        "Funcao vazia nao pode retornar um valor.",
                        r.intervalo,
                    ),
                    (Some(expr), tipo) => {
                        if let Some(obtido) = self.tipo_expressao(expr, Some(&tipo)) {
                            self.exigir_compativel(&tipo, &obtido, expr.intervalo);
                        }
                    }
                }
                true
            }
            Instrucao::Exibicao(e) => {
                self.tipo_expressao(&e.valor, None);
                false
            }
            Instrucao::EscritaArquivo(e) => {
                let caminho = self.tipo_expressao(&e.caminho, None);
                let conteudo = self.tipo_expressao(&e.conteudo, None);
                if caminho.is_some_and(|t| t != Tipo::Texto) {
                    self.erro(
                        "SEM040",
                        "O caminho de escrita deve ser texto.",
                        e.caminho.intervalo,
                    );
                }
                if conteudo.is_some_and(|t| t != Tipo::Texto) {
                    self.erro(
                        "SEM041",
                        "O conteudo escrito deve ser texto.",
                        e.conteudo.intervalo,
                    );
                }
                false
            }
            Instrucao::Condicional(c) => {
                self.exigir_booleano(&c.condicao);
                let sim = self.analisar_bloco(&c.corpo, true);
                let nao = c
                    .alternativa
                    .as_ref()
                    .is_some_and(|b| self.analisar_bloco(b, true));
                sim && nao && c.alternativa.is_some()
            }
            Instrucao::Enquanto(l) => {
                self.exigir_booleano(&l.condicao);
                self.profundidade_lacos += 1;
                self.analisar_bloco(&l.corpo, true);
                self.profundidade_lacos -= 1;
                false
            }
            Instrucao::Para(l) => {
                let iteravel = self.tipo_expressao(&l.iteravel, None);
                let tipo_item = match iteravel {
                    Some(Tipo::Lista(elemento)) => Some(Self::tipo_de_elemento_lista(&elemento)),
                    Some(Tipo::Texto) => Some(Tipo::Caractere),
                    Some(outro) => {
                        self.erro(
                            "SEM050",
                            format!("O valor de 'para' nao e iteravel: {outro}."),
                            l.iteravel.intervalo,
                        );
                        None
                    }
                    None => None,
                };
                self.profundidade_lacos += 1;
                self.escopos.push(HashMap::new());
                if let Some(tipo) = tipo_item {
                    self.declarar(
                        &l.variavel,
                        Simbolo::Variavel {
                            tipo,
                            constante: true,
                        },
                        l.intervalo,
                    );
                }
                self.analisar_bloco(&l.corpo, false);
                let _ = self.escopos.pop();
                self.profundidade_lacos -= 1;
                false
            }
            Instrucao::Combinar(c) => {
                let tipo_base = self.tipo_expressao(&c.valor, None);
                let mut vistos = HashSet::new();
                let mut todos_os_casos_retornam = true;
                let mut variantes_cobertas = HashSet::new();
                let mut booleanos_cobertos = HashSet::new();
                for caso in &c.casos {
                    if !self.eh_constante_semantica(&caso.valor) {
                        self.erro(
                            "SEM061",
                            "O valor de um caso deve ser uma expressao constante.",
                            caso.valor.intervalo,
                        );
                    }
                    if let Some(tipo_caso) = self.tipo_expressao(&caso.valor, tipo_base.as_ref())
                        && let Some(base) = &tipo_base
                    {
                        self.exigir_compativel(base, &tipo_caso, caso.valor.intervalo);
                    }
                    if let Some(chave) = Self::chave_constante(&caso.valor)
                        && !vistos.insert(chave)
                    {
                        self.erro("SEM060", "Caso duplicado em combinar.", caso.intervalo);
                    }
                    if let Some(variante) = Self::variante_enum(&caso.valor) {
                        variantes_cobertas.insert(variante);
                    }
                    if let ExpressaoTipo::Literal(Literal::Booleano(valor)) = &caso.valor.tipo {
                        booleanos_cobertos.insert(*valor);
                    }
                    let retorna = self.analisar_bloco(&caso.corpo, true);
                    todos_os_casos_retornam &= retorna;
                }
                let padrao_retorna = c
                    .padrao
                    .as_ref()
                    .is_some_and(|padrao| self.analisar_bloco(padrao, true));
                let exaustivo = if c.padrao.is_some() {
                    true
                } else if let Some(Tipo::Nomeado(nome)) = &tipo_base {
                    match self.buscar(nome) {
                        Some(Simbolo::Enumeracao { variantes }) => variantes
                            .iter()
                            .all(|variante| variantes_cobertas.contains(variante)),
                        _ => false,
                    }
                } else if tipo_base.as_ref() == Some(&Tipo::Booleano) {
                    booleanos_cobertos.contains(&true) && booleanos_cobertos.contains(&false)
                } else {
                    false
                };
                todos_os_casos_retornam && exaustivo && (c.padrao.is_none() || padrao_retorna)
            }
            Instrucao::Parar(i) | Instrucao::Continuar(i) => {
                if self.profundidade_lacos == 0 {
                    self.erro("SEM004", "Controle de laco fora de um laco.", *i);
                }
                false
            }
            Instrucao::Bloco(b) => self.analisar_bloco(b, true),
            Instrucao::Expressao(e) => {
                self.tipo_expressao(e, None);
                false
            }
        }
    }

    fn exigir_booleano(&mut self, expressao: &Expressao) {
        if let Some(tipo) = self.tipo_expressao(expressao, Some(&Tipo::Booleano)) {
            self.exigir_compativel(&Tipo::Booleano, &tipo, expressao.intervalo);
        }
    }

    fn exigir_compativel(&mut self, esperado: &Tipo, obtido: &Tipo, intervalo: Intervalo) {
        if esperado != obtido {
            self.erro(
                "SEM010",
                format!("Tipo incompativel: esperado {esperado}, encontrado {obtido}."),
                intervalo,
            );
        }
    }

    fn validar_simbolo_importado(&mut self, simbolo: &Simbolo, intervalo: Intervalo) {
        match simbolo {
            Simbolo::Variavel { tipo, .. } => self.validar_tipo(tipo, intervalo),
            Simbolo::Funcao {
                parametros,
                retorno,
                externa,
            } => {
                if !externa {
                    for tipo in parametros {
                        self.validar_tipo(tipo, intervalo);
                    }
                    if let Some(tipo) = retorno
                        && tipo != &Tipo::Vazio
                    {
                        self.validar_tipo(tipo, intervalo);
                    }
                }
            }
            Simbolo::Estrutura { campos } => {
                for tipo in campos.values() {
                    self.validar_tipo(tipo, intervalo);
                }
            }
            Simbolo::Enumeracao { .. } | Simbolo::Modulo { .. } => {}
        }
    }

    fn validar_tipo(&mut self, tipo: &Tipo, intervalo: Intervalo) {
        match tipo {
            Tipo::Vazio => self.erro(
                "SEM023",
                "O tipo 'vazio' so pode ser usado como retorno de funcao.",
                intervalo,
            ),
            Tipo::Nomeado(nome) => {
                if !matches!(
                    self.buscar(nome),
                    Some(Simbolo::Estrutura { .. } | Simbolo::Enumeracao { .. })
                ) {
                    self.erro(
                        "SEM011",
                        format!("Tipo '{nome}' nao declarado ou fora do escopo."),
                        intervalo,
                    );
                }
            }
            Tipo::Lista(elemento) => self.validar_elemento_lista(elemento, intervalo),
            _ => {}
        }
    }

    fn validar_elemento_lista(&mut self, elemento: &TipoElementoLista, intervalo: Intervalo) {
        match elemento {
            TipoElementoLista::Nomeado(nome) => {
                if !matches!(
                    self.buscar(nome),
                    Some(Simbolo::Estrutura { .. } | Simbolo::Enumeracao { .. })
                ) {
                    self.erro(
                        "SEM011",
                        format!("Tipo de elemento '{nome}' nao declarado ou fora do escopo."),
                        intervalo,
                    );
                }
            }
            TipoElementoLista::Lista(interno) => self.validar_elemento_lista(interno, intervalo),
            _ => {}
        }
    }

    fn tipo_de_elemento_lista(elemento: &TipoElementoLista) -> Tipo {
        match elemento {
            TipoElementoLista::Inteiro {
                sinalizado,
                largura,
            } => Tipo::Inteiro {
                sinalizado: *sinalizado,
                largura: *largura,
            },
            TipoElementoLista::Decimal { largura } => Tipo::Decimal { largura: *largura },
            TipoElementoLista::Booleano => Tipo::Booleano,
            TipoElementoLista::Caractere => Tipo::Caractere,
            TipoElementoLista::Texto => Tipo::Texto,
            TipoElementoLista::Lista(interno) => Tipo::Lista((**interno).clone()),
            TipoElementoLista::Nomeado(nome) => Tipo::Nomeado(nome.clone()),
        }
    }

    fn tipo_para_elemento_lista(tipo: &Tipo) -> Option<TipoElementoLista> {
        match tipo {
            Tipo::Inteiro {
                sinalizado,
                largura,
            } => Some(TipoElementoLista::Inteiro {
                sinalizado: *sinalizado,
                largura: *largura,
            }),
            Tipo::Decimal { largura } => Some(TipoElementoLista::Decimal { largura: *largura }),
            Tipo::Booleano => Some(TipoElementoLista::Booleano),
            Tipo::Caractere => Some(TipoElementoLista::Caractere),
            Tipo::Texto => Some(TipoElementoLista::Texto),
            Tipo::Lista(elemento) => Some(TipoElementoLista::Lista(Box::new(elemento.clone()))),
            Tipo::Nomeado(nome) => Some(TipoElementoLista::Nomeado(nome.clone())),
            _ => None,
        }
    }

    fn tipo_alvo(&mut self, alvo: &Expressao) -> Option<Tipo> {
        if matches!(
            &alvo.tipo,
            ExpressaoTipo::AcessoMembro { .. } | ExpressaoTipo::AcessoIndice { .. }
        ) && Self::raiz_identificador(alvo).is_none()
        {
            self.erro(
                "SEM017",
                "O destino da atribuicao precisa partir de uma variavel.",
                alvo.intervalo,
            );
            return None;
        }
        if let Some(raiz) = self.raiz_constante(alvo) {
            self.erro(
                "SEM020",
                format!("Nao e permitido alterar o valor da constante '{raiz}'."),
                alvo.intervalo,
            );
            return None;
        }
        match &alvo.tipo {
            ExpressaoTipo::Identificador(nome) => match self.buscar(nome).cloned() {
                Some(Simbolo::Variavel { tipo, constante }) => {
                    if constante {
                        self.erro(
                            "SEM020",
                            format!("Nao e permitido alterar a constante '{nome}'."),
                            alvo.intervalo,
                        );
                    }
                    Some(tipo)
                }
                Some(_) => {
                    self.erro(
                        "SEM012",
                        format!("'{nome}' nao e uma variavel atribuivel."),
                        alvo.intervalo,
                    );
                    None
                }
                None => {
                    self.erro(
                        "SEM013",
                        format!("Identificador '{nome}' nao declarado."),
                        alvo.intervalo,
                    );
                    None
                }
            },
            ExpressaoTipo::AcessoMembro { objeto, membro } => {
                if let ExpressaoTipo::Identificador(nome_modulo) = &objeto.tipo
                    && let Some(Simbolo::Modulo { exportacoes }) = self.buscar(nome_modulo)
                {
                    return match exportacoes.get(membro) {
                        Some(Simbolo::Variavel {
                            tipo,
                            constante: false,
                        }) => Some(tipo.clone()),
                        Some(Simbolo::Variavel {
                            constante: true, ..
                        }) => {
                            self.erro(
                                "SEM020",
                                format!(
                                    "Nao e permitido alterar a constante '{nome_modulo}.{membro}'."
                                ),
                                alvo.intervalo,
                            );
                            None
                        }
                        Some(_) => {
                            self.erro(
                                "SEM012",
                                format!("'{nome_modulo}.{membro}' nao e uma variavel atribuivel."),
                                alvo.intervalo,
                            );
                            None
                        }
                        None => {
                            self.erro(
                                "SEM014",
                                format!("Membro '{membro}' nao existe no modulo '{nome_modulo}'."),
                                alvo.intervalo,
                            );
                            None
                        }
                    };
                }
                let tipo_objeto = self.tipo_expressao(objeto, None)?;
                match self.buscar_tipo_estrutura(&tipo_objeto, membro) {
                    Some(tipo) => Some(tipo),
                    None => {
                        self.erro(
                            "SEM014",
                            format!("Membro '{membro}' inexistente em {tipo_objeto}."),
                            alvo.intervalo,
                        );
                        None
                    }
                }
            }
            ExpressaoTipo::AcessoIndice { objeto, indice } => {
                let tipo_objeto = self.tipo_expressao(objeto, None)?;
                let tipo_indice = self.tipo_expressao(indice, None);
                if !matches!(tipo_indice, Some(Tipo::Inteiro { .. })) {
                    self.erro("SEM015", "Indice deve ser um inteiro.", indice.intervalo);
                }
                match tipo_objeto {
                    Tipo::Lista(elemento) => Some(Self::tipo_de_elemento_lista(&elemento)),
                    Tipo::Texto => Some(Tipo::Caractere),
                    _ => {
                        self.erro(
                            "SEM016",
                            format!("{tipo_objeto} nao aceita indexacao."),
                            alvo.intervalo,
                        );
                        None
                    }
                }
            }
            _ => {
                self.erro("SEM017", "Destino de atribuicao invalido.", alvo.intervalo);
                None
            }
        }
    }

    fn raiz_constante(&self, expressao: &Expressao) -> Option<String> {
        match &expressao.tipo {
            ExpressaoTipo::Identificador(nome) => match self.buscar(nome) {
                Some(Simbolo::Variavel {
                    constante: true, ..
                }) => Some(nome.clone()),
                _ => None,
            },
            ExpressaoTipo::AcessoMembro { objeto, membro } => {
                if let ExpressaoTipo::Identificador(nome_modulo) = &objeto.tipo
                    && let Some(Simbolo::Modulo { exportacoes }) = self.buscar(nome_modulo)
                    && matches!(
                        exportacoes.get(membro),
                        Some(Simbolo::Variavel {
                            constante: true,
                            ..
                        })
                    )
                {
                    return Some(format!("{nome_modulo}.{membro}"));
                }
                self.raiz_constante(objeto)
            }
            ExpressaoTipo::AcessoIndice { objeto, .. } => self.raiz_constante(objeto),
            _ => None,
        }
    }

    fn raiz_identificador(expressao: &Expressao) -> Option<&str> {
        match &expressao.tipo {
            ExpressaoTipo::Identificador(nome) => Some(nome),
            ExpressaoTipo::AcessoMembro { objeto, .. }
            | ExpressaoTipo::AcessoIndice { objeto, .. } => Self::raiz_identificador(objeto),
            _ => None,
        }
    }

    fn buscar_tipo_estrutura(&self, tipo: &Tipo, membro: &str) -> Option<Tipo> {
        match tipo {
            Tipo::Nomeado(nome) => match self.buscar(nome) {
                Some(Simbolo::Estrutura { campos }) => campos.get(membro).cloned(),
                _ => None,
            },
            _ => None,
        }
    }

    fn tipo_expressao(&mut self, expressao: &Expressao, esperado: Option<&Tipo>) -> Option<Tipo> {
        match &expressao.tipo {
            ExpressaoTipo::Literal(l) => Some(match l {
                Literal::Inteiro(valor) => {
                    let tipo = match esperado {
                        Some(Tipo::Inteiro {
                            sinalizado,
                            largura,
                        }) => Tipo::Inteiro {
                            sinalizado: *sinalizado,
                            largura: *largura,
                        },
                        _ => Tipo::inteiro(true, LarguraInteiro::Bits64),
                    };
                    if let Tipo::Inteiro {
                        sinalizado,
                        largura,
                    } = &tipo
                    {
                        let bits = largura.bits();
                        let valido = if *sinalizado {
                            let limite = 1i128 << (bits - 1);
                            *valor >= -limite && *valor < limite
                        } else {
                            *valor >= 0 && (bits == 64 || *valor < (1i128 << bits))
                        };
                        if !valido {
                            self.erro(
                                "SEM084",
                                format!("Literal inteiro {valor} fora do intervalo de {tipo}."),
                                expressao.intervalo,
                            );
                        }
                        tipo
                    } else {
                        tipo
                    }
                }
                Literal::Decimal(valor) => {
                    let tipo = match esperado {
                        Some(Tipo::Decimal { largura }) => Tipo::Decimal { largura: *largura },
                        _ => Tipo::decimal(LarguraDecimal::Bits64),
                    };
                    let valido = valor.is_finite()
                        && match &tipo {
                            Tipo::Decimal {
                                largura: LarguraDecimal::Bits32,
                            } => valor.abs() <= f32::MAX as f64,
                            _ => true,
                        };
                    if !valido {
                        self.erro(
                            "SEM085",
                            format!("Literal decimal {valor} fora do intervalo de {tipo}."),
                            expressao.intervalo,
                        );
                    }
                    tipo
                }
                Literal::Texto(_) => Tipo::Texto,
                Literal::Caractere(_) => Tipo::Caractere,
                Literal::Booleano(_) => Tipo::Booleano,
                Literal::Nulo => Tipo::Nulo,
            }),
            ExpressaoTipo::Identificador(nome) => {
                if self.inicializando.contains(nome) {
                    self.erro(
                        "SEM022",
                        format!("'{nome}' nao pode ser usado no proprio inicializador."),
                        expressao.intervalo,
                    );
                    return None;
                }
                match self.buscar(nome).cloned() {
                    Some(Simbolo::Variavel { tipo, .. }) => Some(tipo),
                    Some(Simbolo::Funcao { .. }) => {
                        self.erro(
                            "SEM070",
                            format!("Funcao '{nome}' precisa ser chamada."),
                            expressao.intervalo,
                        );
                        None
                    }
                    Some(_) => {
                        self.erro(
                            "SEM071",
                            format!("'{nome}' nao representa um valor."),
                            expressao.intervalo,
                        );
                        None
                    }
                    None => {
                        self.erro(
                            "SEM013",
                            format!("Identificador '{nome}' nao declarado."),
                            expressao.intervalo,
                        );
                        None
                    }
                }
            }
            ExpressaoTipo::Unaria { operador, operando } => {
                if *operador == OperadorUnario::Negativo
                    && let ExpressaoTipo::Literal(Literal::Inteiro(valor)) = &operando.tipo
                {
                    let tipo = match esperado {
                        Some(Tipo::Inteiro {
                            sinalizado: true,
                            largura,
                        }) => Some(Tipo::inteiro(true, *largura)),
                        None => Some(Tipo::inteiro(true, LarguraInteiro::Bits64)),
                        _ => None,
                    };
                    if let Some(Tipo::Inteiro { largura, .. }) = &tipo {
                        let limite = 1i128 << (largura.bits() - 1);
                        if *valor == limite {
                            return tipo;
                        }
                    }
                }
                let tipo = self.tipo_expressao(operando, esperado)?;
                match operador {
                    OperadorUnario::Nao if tipo == Tipo::Booleano => Some(Tipo::Booleano),
                    OperadorUnario::Negativo
                        if matches!(
                            &tipo,
                            Tipo::Decimal { .. }
                                | Tipo::Inteiro {
                                    sinalizado: true,
                                    ..
                                }
                        ) =>
                    {
                        Some(tipo)
                    }
                    OperadorUnario::Positivo if Self::numerico(&tipo) => Some(tipo),
                    _ => {
                        self.erro(
                            "SEM072",
                            format!("Operador unario invalido para {tipo}."),
                            expressao.intervalo,
                        );
                        None
                    }
                }
            }
            ExpressaoTipo::Binaria {
                esquerda,
                operador,
                direita,
            } => {
                let (esq, dir) =
                    if esperado.is_none() && Self::literal_numerico_contextual(esquerda) {
                        let dir = self.tipo_expressao(direita, None)?;
                        let esq = self.tipo_expressao(esquerda, Some(&dir))?;
                        (esq, dir)
                    } else {
                        let esq = self.tipo_expressao(esquerda, esperado)?;
                        let dir = self.tipo_expressao(direita, Some(&esq))?;
                        (esq, dir)
                    };
                use OperadorBinario::*;
                match operador {
                    Soma if esq == Tipo::Texto && dir == Tipo::Texto => Some(Tipo::Texto),
                    Soma if esq == dir && matches!(&esq, Tipo::Lista(_)) => Some(esq),
                    Soma | Subtracao | Multiplicacao | Divisao
                        if Self::numerico(&esq) && esq == dir =>
                    {
                        Some(esq)
                    }
                    Modulo if matches!(&esq, Tipo::Inteiro { .. }) && esq == dir => Some(esq),
                    Igual | Diferente if esq == dir && self.tipo_comparavel(&esq) => {
                        Some(Tipo::Booleano)
                    }
                    Menor | Maior | MenorOuIgual | MaiorOuIgual
                        if esq == dir && Self::numerico(&esq) =>
                    {
                        Some(Tipo::Booleano)
                    }
                    E | Ou if esq == Tipo::Booleano && dir == Tipo::Booleano => {
                        Some(Tipo::Booleano)
                    }
                    _ => {
                        self.erro(
                            "SEM073",
                            format!("Operacao binaria incompativel entre {esq} e {dir}."),
                            expressao.intervalo,
                        );
                        None
                    }
                }
            }
            ExpressaoTipo::Chamada {
                chamada,
                argumentos,
            } => {
                let nome = Self::nome_chamada(chamada);
                let Some(nome) = nome else {
                    self.erro(
                        "SEM074",
                        "Expressao chamada nao possui funcao identificavel.",
                        chamada.intervalo,
                    );
                    return None;
                };
                match self.buscar_qualificado(&nome) {
                    Some(Simbolo::Funcao {
                        parametros,
                        retorno,
                        externa,
                    }) => {
                        if externa {
                            self.erro(
                                "SEM090",
                                format!(
                                    "A assinatura de '{nome}' nao foi resolvida; a biblioteca externa precisa fornecer metadados semanticos."
                                ),
                                expressao.intervalo,
                            );
                        } else if parametros.len() != argumentos.len() {
                            self.erro(
                                "SEM075",
                                format!(
                                    "Funcao '{nome}' espera {} argumento(s), recebeu {}.",
                                    parametros.len(),
                                    argumentos.len()
                                ),
                                expressao.intervalo,
                            );
                        }
                        for (indice, argumento) in argumentos.iter().enumerate() {
                            let tipo_esperado = parametros.get(indice);
                            let tipo = self.tipo_expressao(argumento, tipo_esperado);
                            if let (Some(e), Some(o)) = (tipo_esperado, tipo) {
                                self.exigir_compativel(e, &o, argumento.intervalo);
                            }
                        }
                        retorno
                    }
                    Some(_) => {
                        self.erro(
                            "SEM076",
                            format!("'{nome}' nao e uma funcao."),
                            chamada.intervalo,
                        );
                        None
                    }
                    None => {
                        self.erro(
                            "SEM013",
                            format!("Funcao '{nome}' nao declarada."),
                            chamada.intervalo,
                        );
                        None
                    }
                }
            }
            ExpressaoTipo::AcessoMembro { objeto, membro } => {
                if let ExpressaoTipo::Identificador(nome_modulo) = &objeto.tipo
                    && let Some(Simbolo::Modulo { exportacoes }) = self.buscar(nome_modulo)
                    && let Some(simbolo) = exportacoes.get(membro)
                {
                    return match simbolo {
                        Simbolo::Variavel { tipo, .. } => Some(tipo.clone()),
                        Simbolo::Funcao { .. } => {
                            self.erro(
                                "SEM070",
                                format!("Funcao '{nome_modulo}.{membro}' precisa ser chamada."),
                                expressao.intervalo,
                            );
                            None
                        }
                        _ => {
                            self.erro(
                                "SEM071",
                                format!("'{nome_modulo}.{membro}' nao e um valor."),
                                expressao.intervalo,
                            );
                            None
                        }
                    };
                }
                if let ExpressaoTipo::Identificador(nome_enum) = &objeto.tipo
                    && let Some(Simbolo::Enumeracao { variantes }) = self.buscar(nome_enum)
                {
                    if variantes.contains(membro) {
                        return Some(Tipo::Nomeado(nome_enum.clone()));
                    }
                    self.erro(
                        "SEM077",
                        format!("Variante '{membro}' nao existe em '{nome_enum}'."),
                        expressao.intervalo,
                    );
                    return None;
                }
                let tipo = self.tipo_expressao(objeto, None)?;
                match self.buscar_tipo_estrutura(&tipo, membro) {
                    Some(tipo) => Some(tipo),
                    None => {
                        self.erro(
                            "SEM014",
                            format!("Membro '{membro}' inexistente em {tipo}."),
                            expressao.intervalo,
                        );
                        None
                    }
                }
            }
            ExpressaoTipo::AcessoIndice { objeto, indice } => {
                let tipo = self.tipo_expressao(objeto, None)?;
                let indice_tipo = self.tipo_expressao(indice, None);
                if !matches!(indice_tipo, Some(Tipo::Inteiro { .. })) {
                    self.erro("SEM015", "Indice deve ser um inteiro.", indice.intervalo);
                }
                match tipo {
                    Tipo::Lista(elemento) => Some(Self::tipo_de_elemento_lista(&elemento)),
                    Tipo::Texto => Some(Tipo::Caractere),
                    _ => {
                        self.erro(
                            "SEM016",
                            format!("{tipo} nao aceita indexacao."),
                            expressao.intervalo,
                        );
                        None
                    }
                }
            }
            ExpressaoTipo::Lista(itens) => {
                if itens.is_empty() {
                    if let Some(Tipo::Lista(elemento)) = esperado {
                        return Some(Tipo::Lista(elemento.clone()));
                    }
                    self.erro(
                        "SEM078",
                        "Lista vazia exige tipo contextual declarado.",
                        expressao.intervalo,
                    );
                    return None;
                }
                let tipo_esperado_elemento = match esperado {
                    Some(Tipo::Lista(elemento)) => Some(Self::tipo_de_elemento_lista(elemento)),
                    _ => None,
                };
                let primeiro = self.tipo_expressao(&itens[0], tipo_esperado_elemento.as_ref())?;
                let Some(elemento) = Self::tipo_para_elemento_lista(&primeiro) else {
                    self.erro(
                        "SEM079",
                        format!("Tipo {primeiro} nao pode ser elemento de lista."),
                        itens[0].intervalo,
                    );
                    return None;
                };
                for item in itens.iter().skip(1) {
                    if let Some(tipo) = self.tipo_expressao(item, Some(&primeiro)) {
                        self.exigir_compativel(&primeiro, &tipo, item.intervalo);
                    }
                }
                Some(Tipo::Lista(elemento))
            }
            ExpressaoTipo::ConstrutorEstrutura { nome, campos } => {
                let definicao = match self.buscar(nome).cloned() {
                    Some(Simbolo::Estrutura { campos }) => campos,
                    Some(_) => {
                        self.erro(
                            "SEM080",
                            format!("'{nome}' nao e uma estrutura."),
                            expressao.intervalo,
                        );
                        return None;
                    }
                    None => {
                        self.erro(
                            "SEM011",
                            format!("Estrutura '{nome}' nao declarada."),
                            expressao.intervalo,
                        );
                        return None;
                    }
                };
                let mut recebidos = HashSet::new();
                for campo in campos {
                    if !recebidos.insert(campo.nome.as_str()) {
                        self.erro(
                            "SEM081",
                            format!("Campo '{}' repetido no construtor.", campo.nome),
                            campo.intervalo,
                        );
                    }
                    match definicao.get(&campo.nome) {
                        Some(tipo_esperado) => {
                            if let Some(tipo) =
                                self.tipo_expressao(&campo.valor, Some(tipo_esperado))
                            {
                                self.exigir_compativel(tipo_esperado, &tipo, campo.valor.intervalo);
                            }
                        }
                        None => self.erro(
                            "SEM082",
                            format!("Campo '{}' nao existe em '{nome}'.", campo.nome),
                            campo.intervalo,
                        ),
                    }
                }
                for campo in definicao.keys() {
                    if !recebidos.contains(campo.as_str()) {
                        self.erro(
                            "SEM083",
                            format!("Campo '{campo}' ausente no construtor de '{nome}'."),
                            expressao.intervalo,
                        );
                    }
                }
                Some(Tipo::Nomeado(nome.clone()))
            }
            ExpressaoTipo::LeituraArquivo { caminho } => {
                if let Some(tipo) = self.tipo_expressao(caminho, None)
                    && tipo != Tipo::Texto
                {
                    self.erro(
                        "SEM040",
                        "O caminho de leitura deve ser texto.",
                        caminho.intervalo,
                    );
                }
                Some(Tipo::Texto)
            }
            ExpressaoTipo::ArgumentosCli => Some(Tipo::Lista(TipoElementoLista::Texto)),
            ExpressaoTipo::Agrupada(interna) => self.tipo_expressao(interna, esperado),
        }
    }

    fn nome_chamada(expressao: &Expressao) -> Option<String> {
        match &expressao.tipo {
            ExpressaoTipo::Identificador(nome) => Some(nome.clone()),
            ExpressaoTipo::AcessoMembro { objeto, membro } => {
                Self::nome_chamada(objeto).map(|nome| format!("{nome}.{membro}"))
            }
            _ => None,
        }
    }

    fn variante_enum(expressao: &Expressao) -> Option<String> {
        match &expressao.tipo {
            ExpressaoTipo::AcessoMembro { objeto, membro }
                if matches!(&objeto.tipo, ExpressaoTipo::Identificador(_)) =>
            {
                Some(membro.clone())
            }
            _ => None,
        }
    }

    fn chave_constante(expressao: &Expressao) -> Option<String> {
        match &expressao.tipo {
            ExpressaoTipo::Literal(literal) => Some(format!("L:{literal:?}")),
            ExpressaoTipo::Identificador(nome) => Some(format!("I:{nome}")),
            ExpressaoTipo::AcessoMembro { objeto, membro } => {
                Some(format!("M:{}:{membro}", Self::chave_constante(objeto)?))
            }
            ExpressaoTipo::Unaria { operador, operando } => Some(format!(
                "U:{operador:?}:{}",
                Self::chave_constante(operando)?
            )),
            ExpressaoTipo::Binaria {
                esquerda,
                operador,
                direita,
            } => Some(format!(
                "B:{}:{operador:?}:{}",
                Self::chave_constante(esquerda)?,
                Self::chave_constante(direita)?
            )),
            ExpressaoTipo::Agrupada(interna) => Self::chave_constante(interna),
            _ => None,
        }
    }

    fn eh_constante_semantica(&self, expressao: &Expressao) -> bool {
        match &expressao.tipo {
            ExpressaoTipo::Literal(_) => true,
            ExpressaoTipo::Identificador(nome) => matches!(
                self.buscar(nome),
                Some(Simbolo::Variavel {
                    constante: true,
                    ..
                })
            ),
            ExpressaoTipo::AcessoMembro { objeto, membro } => {
                if let ExpressaoTipo::Identificador(nome) = &objeto.tipo {
                    matches!(
                        self.buscar(nome),
                        Some(Simbolo::Enumeracao { variantes }) if variantes.contains(membro)
                    )
                } else {
                    false
                }
            }
            ExpressaoTipo::Unaria { operando, .. } | ExpressaoTipo::Agrupada(operando) => {
                self.eh_constante_semantica(operando)
            }
            ExpressaoTipo::Binaria {
                esquerda, direita, ..
            } => self.eh_constante_semantica(esquerda) && self.eh_constante_semantica(direita),
            ExpressaoTipo::Lista(itens) => {
                itens.iter().all(|item| self.eh_constante_semantica(item))
            }
            _ => false,
        }
    }

    fn literal_numerico_contextual(expressao: &Expressao) -> bool {
        match &expressao.tipo {
            ExpressaoTipo::Literal(Literal::Inteiro(_) | Literal::Decimal(_)) => true,
            ExpressaoTipo::Unaria {
                operador: OperadorUnario::Negativo | OperadorUnario::Positivo,
                operando,
            }
            | ExpressaoTipo::Agrupada(operando) => Self::literal_numerico_contextual(operando),
            _ => false,
        }
    }

    fn tipo_comparavel(&self, tipo: &Tipo) -> bool {
        match tipo {
            Tipo::Inteiro { .. }
            | Tipo::Decimal { .. }
            | Tipo::Booleano
            | Tipo::Caractere
            | Tipo::Texto
            | Tipo::Nulo => true,
            Tipo::Nomeado(nome) => {
                matches!(self.buscar(nome), Some(Simbolo::Enumeracao { .. }))
            }
            Tipo::Vazio | Tipo::Lista(_) => false,
        }
    }

    fn numerico(tipo: &Tipo) -> bool {
        matches!(tipo, Tipo::Inteiro { .. } | Tipo::Decimal { .. })
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::parser;

    fn erros(codigo: &str) -> Vec<ErroSemantico> {
        let programa = parser::analisar(codigo).expect("programa sintaticamente valido");
        analisar(&programa).erros
    }

    #[test]
    fn aceita_programa_tipado_e_chamadas_antecipadas() {
        let codigo = r#"
            funcao principal(): {
                variavel resultado: i64 = somar(10, 20);
                exibir(resultado);
            };
            funcao somar(a: i64, b: i64) -> i64: {
                retornar a + b;
            };
        "#;
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn permite_concatenacao_de_listas_homogeneas() {
        let codigo = "funcao principal(): { variavel a: lista_i32 = [1]; variavel b: lista_i32 = [2]; variavel c: lista_i32 = a + b; };";
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn rejeita_identificador_nao_declarado() {
        assert!(
            erros("funcao f(): { exibir(naoExiste); };")
                .iter()
                .any(|e| e.codigo == "SEM013")
        );
    }

    #[test]
    fn rejeita_atribuicao_a_constante() {
        assert!(
            erros("funcao f(): { constante X: i32 = 1; X = 2; };")
                .iter()
                .any(|e| e.codigo == "SEM020")
        );
    }

    #[test]
    fn rejeita_condicao_nao_booleana() {
        assert!(
            erros("funcao f(): { se (1): {}; };")
                .iter()
                .any(|e| e.codigo == "SEM010")
        );
    }

    #[test]
    fn permite_atribuicao_a_variavel_publica_de_modulo() {
        let codigo = r#"
            modulo dados: {
                publico variavel contador: i32 = 0;
            };
            funcao atualizar(): { dados.contador = 1; };
        "#;
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn impede_atribuicao_a_constante_publica_de_modulo() {
        let codigo = r#"
            modulo dados: {
                publico constante limite: i32 = 10;
            };
            funcao atualizar(): { dados.limite = 1; };
        "#;
        assert!(erros(codigo).iter().any(|e| e.codigo == "SEM020"));
    }

    #[test]
    fn permite_chamada_qualificada_de_funcao_publica() {
        let codigo = r#"
            modulo matematica: {
                publico funcao dobro(x: i32) -> i32: { retornar x * 2; };
            };
            funcao calcular() -> i32: { retornar matematica.dobro(4); };
        "#;
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn combinar_booleano_exaustivo_satisfaz_retorno() {
        let codigo = r#"
            funcao converter(ativo: booleano) -> i32: {
                combinar ativo: {
                    caso verdadeiro: { retornar 1; };
                    caso falso: { retornar 0; };
                };
            };
        "#;
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn rejeita_literal_decimal_fora_do_intervalo_d32() {
        let codigo = "variavel grande: d32 = 340282366920938463463374607431768211456.0;";
        assert!(erros(codigo).iter().any(|e| e.codigo == "SEM085"));
    }

    #[test]
    fn rejeita_negacao_de_inteiro_sem_sinal() {
        assert!(
            erros("variavel valor: u8 = -1;")
                .iter()
                .any(|e| e.codigo == "SEM072")
        );
    }

    #[test]
    fn rejeita_modulo_de_decimal() {
        assert!(
            erros("variavel valor: d32 = 5.0 % 2.0;")
                .iter()
                .any(|e| e.codigo == "SEM073")
        );
    }

    #[test]
    fn rejeita_comparacao_de_igualdade_entre_estruturas() {
        let codigo = r#"
            estrutura Ponto: { x: i32; }
            funcao comparar(a: Ponto, b: Ponto) -> booleano: {
                retornar a == b;
            };
        "#;
        assert!(erros(codigo).iter().any(|e| e.codigo == "SEM073"));
    }

    #[test]
    fn infere_tipo_do_literal_numerico_pelo_operando_direito() {
        let codigo = r#"
            funcao somar(x: i32) -> i32: {
                retornar 1 + x;
            };
        "#;
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn rejeita_argumentos_e_retornos_incompativeis() {
        let codigo = "funcao f(x: texto) -> i32: { retornar x; };";
        assert!(erros(codigo).iter().any(|e| e.codigo == "SEM010"));
    }

    #[test]
    fn valida_campos_de_estrutura_e_construtores() {
        let codigo = r#"
            estrutura Pessoa: { nome: texto, idade: i32; }
            funcao f(): {
                variavel p: Pessoa = Pessoa(nome = "Ana", idade = 20);
                exibir(p.idade);
            };
        "#;
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn rejeita_campo_ausente_e_campo_desconhecido() {
        let codigo = r#"
            estrutura Pessoa: { nome: texto, idade: i32; }
            funcao f(): { variavel p: Pessoa = Pessoa(nome = "Ana", outro = 3); };
        "#;
        let encontrados = erros(codigo);
        assert!(encontrados.iter().any(|e| e.codigo == "SEM082"));
        assert!(encontrados.iter().any(|e| e.codigo == "SEM083"));
    }

    #[test]
    fn valida_variantes_de_enumeracao() {
        assert!(
            erros("sin Estado: { Ativo, Inativo }; funcao f(): { exibir(Estado.Ativo); };")
                .is_empty()
        );
        assert!(
            erros("sin Estado: { Ativo, Inativo }; funcao f(): { exibir(Estado.Fantasma); };")
                .iter()
                .any(|e| e.codigo == "SEM077")
        );
    }

    #[test]
    fn valida_listas_homogeneas_e_indices() {
        assert!(
            erros("funcao f(): { variavel xs: lista_i32 = [1, 2, 3]; exibir(xs[0]); };").is_empty()
        );
        assert!(
            erros("funcao f(): { variavel xs: lista_i32 = [1, verdadeiro]; };")
                .iter()
                .any(|e| e.codigo == "SEM010")
        );
    }

    #[test]
    fn valida_retorno_obrigatorio_em_todos_os_caminhos_condicionais() {
        let codigo =
            "funcao f(x: booleano) -> i32: { se (x): { retornar 1; } senao: { retornar 2; } };";
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
        assert!(
            erros("funcao f() -> i32: { se (verdadeiro): { retornar 1; }; };")
                .iter()
                .any(|e| e.codigo == "SEM030")
        );
    }

    #[test]
    fn detecta_autorreferencia_em_inicializador_global() {
        assert!(
            erros("variavel valor: i32 = valor;")
                .iter()
                .any(|e| e.codigo == "SEM022")
        );
    }

    #[test]
    fn permite_funcao_antes_da_declaracao_global() {
        let codigo = "funcao obter() -> i32: { retornar valor; }; variavel valor: i32 = 7;";
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn permite_constante_derivada_de_constante_anterior() {
        let codigo = "constante BASE: i32 = 10; constante TOTAL: i32 = BASE + 5;";
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn importa_funcao_publica_de_modulo_local() {
        let codigo = r#"
            modulo matematica: {
                publico funcao dobro(x: i32) -> i32: { retornar x * 2; };
            };
            importar matematica(dobro);
            funcao calcular() -> i32: { retornar dobro(4); };
        "#;
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn rejeita_importacao_de_recurso_privado() {
        let codigo = r#"
            modulo interno: {
                funcao segredo() -> i32: { retornar 1; };
            };
            importar interno(segredo);
        "#;
        assert!(erros(codigo).iter().any(|e| e.codigo == "SEM091"));
    }

    #[test]
    fn rejeita_uso_de_importacao_externa_sem_assinatura() {
        let codigo = "importar sistema(iniciar); funcao f(): { iniciar(); };";
        assert!(erros(codigo).iter().any(|e| e.codigo == "SEM090"));
    }

    #[test]
    fn valida_assinatura_de_funcao_importada_externa() {
        let codigo = "importar matematica(somar); funcao f() -> i32: { retornar somar(2, 3); };";
        let programa = parser::analisar(codigo).expect("programa sintaticamente valido");
        let importacoes = [ImportacaoResolvida {
            biblioteca: "matematica".to_string(),
            recurso: "somar".to_string(),
            simbolo: TipoSimboloImportado::Funcao {
                parametros: vec![
                    Tipo::inteiro(true, LarguraInteiro::Bits32),
                    Tipo::inteiro(true, LarguraInteiro::Bits32),
                ],
                retorno: Tipo::inteiro(true, LarguraInteiro::Bits32),
            },
        }];
        assert!(analisar_com_importacoes(&programa, &importacoes).valido());
    }

    #[test]
    fn rejeita_argumento_incompativel_em_funcao_importada() {
        let codigo = "importar matematica(somar); funcao f(): { somar(verdadeiro, 3); };";
        let programa = parser::analisar(codigo).expect("programa sintaticamente valido");
        let importacoes = [ImportacaoResolvida {
            biblioteca: "matematica".to_string(),
            recurso: "somar".to_string(),
            simbolo: TipoSimboloImportado::Funcao {
                parametros: vec![
                    Tipo::inteiro(true, LarguraInteiro::Bits32),
                    Tipo::inteiro(true, LarguraInteiro::Bits32),
                ],
                retorno: Tipo::inteiro(true, LarguraInteiro::Bits32),
            },
        }];
        assert!(
            analisar_com_importacoes(&programa, &importacoes)
                .erros
                .iter()
                .any(|e| e.codigo == "SEM010")
        );
    }

    #[test]
    fn rejeita_tipo_vazio_em_variaveis() {
        assert!(
            erros("variavel invalida: vazio = nulo;")
                .iter()
                .any(|e| e.codigo == "SEM023")
        );
    }

    #[test]
    fn aceita_limite_minimo_de_inteiro_com_sinal() {
        assert!(erros("variavel minimo: i8 = -128;").is_empty());
        assert!(
            erros("variavel minimo: i8 = -129;")
                .iter()
                .any(|e| e.codigo == "SEM084")
        );
    }

    #[test]
    fn detecta_campos_e_variantes_duplicados() {
        let codigo = "estrutura P: { x: i32, x: i32; } sin E: { A, A };";
        let encontrados = erros(codigo);
        assert!(encontrados.iter().any(|e| e.codigo == "SEM018"));
        assert!(encontrados.iter().any(|e| e.codigo == "SEM019"));
    }

    #[test]
    fn detectar_casos_duplicados_ignorando_parenteses() {
        let codigo = "funcao f(x: i32): { combinar x: { caso 1: {}; caso (1): {}; }; };";
        assert!(erros(codigo).iter().any(|e| e.codigo == "SEM060"));
    }

    #[test]
    fn combinar_enum_exaustivo_satisfaz_retorno() {
        let codigo = r#"
            sin Estado: { Ativo, Inativo };
            funcao converter(estado: Estado) -> i32: {
                combinar estado: {
                    caso Estado.Ativo: { retornar 1; };
                    caso Estado.Inativo: { retornar 0; };
                };
            };
        "#;
        assert!(erros(codigo).is_empty(), "{:?}", erros(codigo));
    }

    #[test]
    fn combinar_enum_incompleto_nao_satisfaz_retorno() {
        let codigo = r#"
            sin Estado: { Ativo, Inativo };
            funcao converter(estado: Estado) -> i32: {
                combinar estado: {
                    caso Estado.Ativo: { retornar 1; };
                };
            };
        "#;
        assert!(erros(codigo).iter().any(|e| e.codigo == "SEM030"));
    }

    #[test]
    fn detecta_tipo_nao_iteravel_em_para() {
        assert!(
            erros("funcao f(): { para (x em 1): {}; };")
                .iter()
                .any(|e| e.codigo == "SEM050")
        );
    }
}
