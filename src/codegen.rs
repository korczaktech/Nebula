pub mod backend_c;

pub mod ir {
    use crate::ast::Intervalo;

    #[derive(Clone, Debug, PartialEq, Eq, Hash)]
    pub enum TipoIr {
        Inteiro { sinalizado: bool, largura: u8 },
        Decimal { largura: u8 },
        Booleano,
        Caractere,
        Texto,
        Vazio,
        Nulo,
        Lista(Box<TipoIr>),
        Nomeado(String),
        Desconhecido,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum ConstanteIr {
        Inteiro(i128),
        Decimal(f64),
        Texto(String),
        Caractere(char),
        Booleano(bool),
        Nulo,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct ExpressaoIr {
        pub tipo: TipoIr,
        pub intervalo: Intervalo,
        pub valor: ExpressaoIrTipo,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum ExpressaoIrTipo {
        Constante(ConstanteIr),
        Variavel(String),
        Unaria {
            operador: String,
            operando: Box<ExpressaoIr>,
        },
        Binaria {
            esquerda: Box<ExpressaoIr>,
            operador: String,
            direita: Box<ExpressaoIr>,
        },
        Chamada {
            nome: String,
            argumentos: Vec<ExpressaoIr>,
        },
        AcessoCampo {
            objeto: Box<ExpressaoIr>,
            campo: String,
        },
        AcessoIndice {
            objeto: Box<ExpressaoIr>,
            indice: Box<ExpressaoIr>,
        },
        Lista(Vec<ExpressaoIr>),
        Estrutura {
            nome: String,
            campos: Vec<(String, ExpressaoIr)>,
        },
        LerArquivo(Box<ExpressaoIr>),
        ArgumentosCli,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct CampoIr {
        pub nome: String,
        pub tipo: TipoIr,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum DeclaracaoIr {
        VariavelGlobal {
            nome: String,
            tipo: TipoIr,
            valor: ExpressaoIr,
            constante: bool,
            publica: bool,
        },
        Estrutura {
            nome: String,
            campos: Vec<CampoIr>,
            publica: bool,
        },
        Enumeracao {
            nome: String,
            variantes: Vec<String>,
            publica: bool,
        },
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct ParametroIr {
        pub nome: String,
        pub tipo: TipoIr,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct FuncaoIr {
        pub nome: String,
        pub parametros: Vec<ParametroIr>,
        pub retorno: TipoIr,
        pub corpo: BlocoIr,
        pub publica: bool,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct ProgramaIr {
        pub declaracoes: Vec<DeclaracaoIr>,
        pub funcoes: Vec<FuncaoIr>,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct BlocoIr {
        pub instrucoes: Vec<InstrucaoIr>,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub enum InstrucaoIr {
        DeclaracaoLocal {
            nome: String,
            tipo: TipoIr,
            valor: ExpressaoIr,
            constante: bool,
        },
        Atribuicao {
            alvo: ExpressaoIr,
            valor: ExpressaoIr,
        },
        Retorno(Option<ExpressaoIr>),
        Exibir(ExpressaoIr),
        EscreverArquivo {
            caminho: ExpressaoIr,
            conteudo: ExpressaoIr,
        },
        Se {
            condicao: ExpressaoIr,
            corpo: BlocoIr,
            alternativa: Option<BlocoIr>,
        },
        Enquanto {
            condicao: ExpressaoIr,
            corpo: BlocoIr,
        },
        Para {
            variavel: String,
            tipo_variavel: TipoIr,
            iteravel: ExpressaoIr,
            corpo: BlocoIr,
        },
        Combinar {
            valor: ExpressaoIr,
            casos: Vec<CasoIr>,
            padrao: Option<BlocoIr>,
        },
        Parar,
        Continuar,
        Bloco(BlocoIr),
        Expressao(ExpressaoIr),
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct CasoIr {
        pub valor: ExpressaoIr,
        pub corpo: BlocoIr,
    }
}

pub mod simbolos {
    use super::ir::TipoIr;
    use crate::ast::*;
    use std::collections::HashMap;

    #[derive(Clone, Debug, PartialEq)]
    pub struct AssinaturaFuncao {
        pub parametros: Vec<TipoIr>,
        pub retorno: TipoIr,
    }

    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct TabelaSimbolos {
        pub funcoes: HashMap<String, AssinaturaFuncao>,
        pub globais: HashMap<String, TipoIr>,
        pub estruturas: HashMap<String, HashMap<String, TipoIr>>,
        pub enumeracoes: HashMap<String, Vec<String>>,
        pub importacoes: HashMap<String, String>,
    }

    impl TabelaSimbolos {
        pub fn construir(programa: &Programa) -> Self {
            let mut tabela = Self::default();
            let mut modulos = HashMap::new();
            coletar_modulos_canonicos(&mut modulos, &programa.itens, "");
            coletar_importacoes(&mut tabela, &programa.itens, "", &modulos);
            coletar_itens(&mut tabela, &programa.itens, "");
            tabela
        }
    }

    fn coletar_modulos_canonicos(
        modulos: &mut HashMap<String, String>,
        itens: &[Item],
        prefixo: &str,
    ) {
        for item in itens {
            let Item::Declaracao(Declaracao::Modulo(modulo)) = item else { continue };
            let caminho = qualificar(prefixo, &modulo.nome);
            modulos
                .entry(modulo.nome.clone())
                .and_modify(|atual| {
                    let profundidade_atual = atual.matches('.').count();
                    let profundidade_nova = caminho.matches('.').count();
                    if profundidade_nova < profundidade_atual
                        || (profundidade_nova == profundidade_atual && caminho < *atual)
                    {
                        *atual = caminho.clone();
                    }
                })
                .or_insert_with(|| caminho.clone());
            coletar_modulos_canonicos(modulos, &modulo.itens, &caminho);
        }
    }

    fn coletar_importacoes(
        tabela: &mut TabelaSimbolos,
        itens: &[Item],
        prefixo: &str,
        modulos: &HashMap<String, String>,
    ) {
        for item in itens {
            let Item::Declaracao(declaracao) = item else { continue };
            match declaracao {
                Declaracao::Modulo(modulo) => {
                    coletar_importacoes(
                        tabela,
                        &modulo.itens,
                        &qualificar(prefixo, &modulo.nome),
                        modulos,
                    );
                }
                Declaracao::Importacao(importacao) => {
                    let caminho_modulo = modulos.get(&importacao.biblioteca)
                        .cloned()
                        .unwrap_or_else(|| qualificar(prefixo, &importacao.biblioteca));
                    let destino = qualificar(&caminho_modulo, &importacao.recurso);
                    tabela.importacoes.insert(
                        qualificar(prefixo, &importacao.recurso),
                        destino.clone(),
                    );
                    tabela.importacoes.entry(importacao.recurso.clone()).or_insert(destino);
                }
                _ => {}
            }
        }
    }

    fn resolver_tipo_importado(tipo: &TipoIr, tabela: &TabelaSimbolos, prefixo: &str) -> TipoIr {
        match tipo {
            TipoIr::Nomeado(nome) => {
                if nome.contains('.') {
                    return TipoIr::Nomeado(nome.clone());
                }
                let chave = qualificar(prefixo, nome);
                let resolvido = tabela
                    .importacoes
                    .get(&chave)
                    .or_else(|| tabela.importacoes.get(nome))
                    .cloned()
                    .unwrap_or_else(|| qualificar(prefixo, nome));
                TipoIr::Nomeado(resolvido)
            }
            TipoIr::Lista(elemento) => {
                TipoIr::Lista(Box::new(resolver_tipo_importado(elemento, tabela, prefixo)))
            }
            _ => tipo.clone(),
        }
    }

    fn coletar_itens(tabela: &mut TabelaSimbolos, itens: &[Item], prefixo: &str) {
        for item in itens {
            if let Item::Declaracao(declaracao) = item {
                coletar_declaracao(tabela, declaracao, prefixo);
            }
        }
    }

    fn coletar_declaracao(tabela: &mut TabelaSimbolos, declaracao: &Declaracao, prefixo: &str) {
        match declaracao {
            Declaracao::Modulo(modulo) => {
                let nome = qualificar(prefixo, &modulo.nome);
                coletar_itens(tabela, &modulo.itens, &nome);
            }
            Declaracao::Variavel(variavel) => {
                tabela.globais.insert(
                    qualificar(prefixo, &variavel.nome),
                    resolver_tipo_importado(&converter_tipo(&variavel.tipo), tabela, prefixo),
                );
            }
            Declaracao::Constante(constante) => {
                tabela.globais.insert(
                    qualificar(prefixo, &constante.nome),
                    resolver_tipo_importado(&converter_tipo(&constante.tipo), tabela, prefixo),
                );
            }
            Declaracao::Estrutura(estrutura) => {
                let campos = estrutura
                    .campos
                    .iter()
                    .map(|campo| (
                        campo.nome.clone(),
                        resolver_tipo_importado(&converter_tipo(&campo.tipo), tabela, prefixo),
                    ))
                    .collect();
                tabela.estruturas.insert(qualificar(prefixo, &estrutura.nome), campos);
            }
            Declaracao::Enumeracao(enumeracao) => {
                tabela.enumeracoes.insert(
                    qualificar(prefixo, &enumeracao.nome),
                    enumeracao.variantes.iter().map(|v| v.nome.clone()).collect(),
                );
            }
            Declaracao::Funcao(funcao) => {
                tabela.funcoes.insert(
                    qualificar(prefixo, &funcao.nome),
                    AssinaturaFuncao {
                        parametros: funcao.parametros.iter()
                            .map(|p| resolver_tipo_importado(&converter_tipo(&p.tipo), tabela, prefixo))
                            .collect(),
                        retorno: funcao.retorno.as_ref()
                            .map(|tipo| resolver_tipo_importado(&converter_tipo(tipo), tabela, prefixo))
                            .unwrap_or(TipoIr::Vazio),
                    },
                );
            }
            Declaracao::Importacao(_) => {}
        }
    }

    pub fn qualificar(prefixo: &str, nome: &str) -> String {
        if prefixo.is_empty() {
            nome.to_string()
        } else {
            format!("{prefixo}.{nome}")
        }
    }

    pub fn converter_tipo(tipo: &Tipo) -> TipoIr {
        match tipo {
            Tipo::Inteiro { sinalizado, largura } => TipoIr::Inteiro {
                sinalizado: *sinalizado,
                largura: largura.bits(),
            },
            Tipo::Decimal { largura } => TipoIr::Decimal { largura: largura.bits() },
            Tipo::Booleano => TipoIr::Booleano,
            Tipo::Caractere => TipoIr::Caractere,
            Tipo::Texto => TipoIr::Texto,
            Tipo::Vazio => TipoIr::Vazio,
            Tipo::Nulo => TipoIr::Nulo,
            Tipo::Lista(elemento) => TipoIr::Lista(Box::new(converter_tipo_elemento(elemento))),
            Tipo::Nomeado(nome) => TipoIr::Nomeado(nome.clone()),
        }
    }

    fn converter_tipo_elemento(tipo: &TipoElementoLista) -> TipoIr {
        match tipo {
            TipoElementoLista::Inteiro { sinalizado, largura } => TipoIr::Inteiro {
                sinalizado: *sinalizado,
                largura: largura.bits(),
            },
            TipoElementoLista::Decimal { largura } => TipoIr::Decimal { largura: largura.bits() },
            TipoElementoLista::Booleano => TipoIr::Booleano,
            TipoElementoLista::Caractere => TipoIr::Caractere,
            TipoElementoLista::Texto => TipoIr::Texto,
            TipoElementoLista::Lista(elemento) => TipoIr::Lista(Box::new(converter_tipo_elemento(elemento))),
            TipoElementoLista::Nomeado(nome) => TipoIr::Nomeado(nome.clone()),
        }
    }
}

pub mod baixar {
    use super::ir::*;
    use super::simbolos::{converter_tipo, qualificar, TabelaSimbolos};
    use crate::ast::*;
    use std::collections::HashMap;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ErroCodegen {
        pub codigo: &'static str,
        pub mensagem: String,
        pub intervalo: Intervalo,
    }

    #[derive(Clone, Debug, PartialEq)]
    pub struct ResultadoCodegen {
        pub programa: Option<ProgramaIr>,
        pub erros: Vec<ErroCodegen>,
    }

    impl ResultadoCodegen {
        pub fn valido(&self) -> bool {
            self.erros.is_empty() && self.programa.is_some()
        }
    }

    struct Baixador<'a> {
        simbolos: &'a TabelaSimbolos,
        escopos: Vec<HashMap<String, TipoIr>>,
        prefixo: String,
        retorno_atual: TipoIr,
        erros: Vec<ErroCodegen>,
        profundidade_lacos: usize,
    }

    pub fn baixar(programa: &Programa) -> ResultadoCodegen {
        let simbolos = TabelaSimbolos::construir(programa);
        let mut baixador = Baixador {
            simbolos: &simbolos,
            escopos: vec![HashMap::new()],
            prefixo: String::new(),
            retorno_atual: TipoIr::Vazio,
            erros: Vec::new(),
            profundidade_lacos: 0,
        };
        let mut declaracoes = Vec::new();
        let mut funcoes = Vec::new();
        baixador.baixar_itens(&programa.itens, &mut declaracoes, &mut funcoes);
        let resultado = ProgramaIr { declaracoes, funcoes };
        if baixador.erros.is_empty() {
            ResultadoCodegen { programa: Some(resultado), erros: Vec::new() }
        } else {
            ResultadoCodegen { programa: None, erros: baixador.erros }
        }
    }

    impl Baixador<'_> {
        fn erro(&mut self, codigo: &'static str, mensagem: impl Into<String>, intervalo: Intervalo) {
            self.erros.push(ErroCodegen { codigo, mensagem: mensagem.into(), intervalo });
        }

        fn nome(&self, nome: &str) -> String {
            qualificar(&self.prefixo, nome)
        }

        fn resolver_nome(&self, nome: &str) -> String {
            if self.buscar_local(nome).is_some() {
                return nome.to_string();
            }
            if nome.contains('.') {
                return nome.to_string();
            }
            if let Some(destino) = self.simbolos.importacoes.get(&self.nome(nome)) {
                return destino.clone();
            }
            if let Some(destino) = self.simbolos.importacoes.get(nome) {
                return destino.clone();
            }
            if self.simbolos.funcoes.contains_key(nome)
                || self.simbolos.globais.contains_key(nome)
                || self.simbolos.estruturas.contains_key(nome)
                || self.simbolos.enumeracoes.contains_key(nome)
            {
                nome.to_string()
            } else {
                self.nome(nome)
            }
        }

        fn resolver_tipo(&self, tipo: &TipoIr) -> TipoIr {
            match tipo {
                TipoIr::Nomeado(nome) => TipoIr::Nomeado(self.resolver_nome(nome)),
                TipoIr::Lista(elemento) => TipoIr::Lista(Box::new(self.resolver_tipo(elemento))),
                _ => tipo.clone(),
            }
        }

        fn buscar_estrutura(&self, nome: &str) -> Option<&HashMap<String, TipoIr>> {
            if let Some(definicao) = self.simbolos.estruturas.get(nome) {
                return Some(definicao);
            }
            let nome_curto = nome.rsplit('.').next().unwrap_or(nome);
            let mut correspondencias = self.simbolos.estruturas.iter()
                .filter(|(candidato, _)| candidato.rsplit('.').next() == Some(nome_curto));
            let primeira = correspondencias.next()?;
            if correspondencias.next().is_none() {
                Some(primeira.1)
            } else {
                None
            }
        }

        fn baixar_itens(
            &mut self,
            itens: &[Item],
            declaracoes: &mut Vec<DeclaracaoIr>,
            funcoes: &mut Vec<FuncaoIr>,
        ) {
            for item in itens {
                if let Item::Declaracao(declaracao) = item {
                    self.baixar_declaracao(declaracao, declaracoes, funcoes);
                }
            }
        }

        fn baixar_declaracao(
            &mut self,
            declaracao: &Declaracao,
            declaracoes: &mut Vec<DeclaracaoIr>,
            funcoes: &mut Vec<FuncaoIr>,
        ) {
            match declaracao {
                Declaracao::Importacao(_) => {}
                Declaracao::Modulo(modulo) => {
                    let anterior = self.prefixo.clone();
                    self.prefixo = self.nome(&modulo.nome);
                    self.baixar_itens(&modulo.itens, declaracoes, funcoes);
                    self.prefixo = anterior;
                }
                Declaracao::Variavel(variavel) => {
                    let tipo = self.resolver_tipo(&converter_tipo(&variavel.tipo));
                    let valor = self.baixar_expressao_com_tipo(&variavel.inicializador, &tipo);
                    declaracoes.push(DeclaracaoIr::VariavelGlobal {
                        nome: self.nome(&variavel.nome),
                        tipo,
                        valor,
                        constante: false,
                        publica: variavel.modificadores.visibilidade == Visibilidade::Publica,
                    });
                }
                Declaracao::Constante(constante) => {
                    let tipo = self.resolver_tipo(&converter_tipo(&constante.tipo));
                    let valor = self.baixar_expressao_com_tipo(&constante.valor, &tipo);
                    declaracoes.push(DeclaracaoIr::VariavelGlobal {
                        nome: self.nome(&constante.nome),
                        tipo,
                        valor,
                        constante: true,
                        publica: constante.modificadores.visibilidade == Visibilidade::Publica,
                    });
                }
                Declaracao::Estrutura(estrutura) => {
                    declaracoes.push(DeclaracaoIr::Estrutura {
                        nome: self.nome(&estrutura.nome),
                        campos: estrutura.campos.iter().map(|campo| CampoIr {
                            nome: campo.nome.clone(),
                            tipo: self.resolver_tipo(&converter_tipo(&campo.tipo)),
                        }).collect(),
                        publica: estrutura.modificadores.visibilidade == Visibilidade::Publica,
                    });
                }
                Declaracao::Enumeracao(enumeracao) => {
                    declaracoes.push(DeclaracaoIr::Enumeracao {
                        nome: self.nome(&enumeracao.nome),
                        variantes: enumeracao.variantes.iter().map(|v| v.nome.clone()).collect(),
                        publica: enumeracao.modificadores.visibilidade == Visibilidade::Publica,
                    });
                }
                Declaracao::Funcao(funcao) => {
                    funcoes.push(self.baixar_funcao(funcao));
                }
            }
        }

        fn baixar_funcao(&mut self, funcao: &Funcao) -> FuncaoIr {
            let nome = self.nome(&funcao.nome);
            let retorno_anterior = self.retorno_atual.clone();
            let retorno = funcao.retorno.as_ref().map(converter_tipo)
                .map(|tipo| self.resolver_tipo(&tipo)).unwrap_or(TipoIr::Vazio);
            self.retorno_atual = retorno.clone();
            self.escopos.push(HashMap::new());
            let parametros = funcao.parametros.iter().map(|parametro| {
                let tipo = self.resolver_tipo(&converter_tipo(&parametro.tipo));
                self.declarar_local(&parametro.nome, tipo.clone(), parametro.intervalo);
                ParametroIr { nome: parametro.nome.clone(), tipo }
            }).collect();
            let corpo = self.baixar_bloco(&funcao.corpo);
            let _ = self.escopos.pop();
            self.retorno_atual = retorno_anterior;
            FuncaoIr {
                nome,
                parametros,
                retorno,
                corpo,
                publica: funcao.modificadores.visibilidade == Visibilidade::Publica,
            }
        }

        fn baixar_bloco(&mut self, bloco: &Bloco) -> BlocoIr {
            self.escopos.push(HashMap::new());
            let instrucoes = bloco.instrucoes.iter().filter_map(|i| self.baixar_instrucao(i)).collect();
            let _ = self.escopos.pop();
            BlocoIr { instrucoes }
        }

        fn baixar_instrucao(&mut self, instrucao: &Instrucao) -> Option<InstrucaoIr> {
            match instrucao {
                Instrucao::Declaracao(Declaracao::Variavel(v)) => {
                    let tipo = self.resolver_tipo(&converter_tipo(&v.tipo));
                    let valor = self.baixar_expressao_com_tipo(&v.inicializador, &tipo);
                    self.declarar_local(&v.nome, tipo.clone(), v.intervalo);
                    Some(InstrucaoIr::DeclaracaoLocal { nome: v.nome.clone(), tipo, valor, constante: false })
                }
                Instrucao::Declaracao(Declaracao::Constante(c)) => {
                    let tipo = self.resolver_tipo(&converter_tipo(&c.tipo));
                    let valor = self.baixar_expressao_com_tipo(&c.valor, &tipo);
                    self.declarar_local(&c.nome, tipo.clone(), c.intervalo);
                    Some(InstrucaoIr::DeclaracaoLocal { nome: c.nome.clone(), tipo, valor, constante: true })
                }
                Instrucao::Declaracao(d) => {
                    self.erro("CG001", "Declaracao de tipo ou funcao dentro de bloco nao pode ser baixada nesta fase.", intervalo_declaracao(d));
                    None
                }
                Instrucao::Atribuicao(a) => {
                    let alvo = self.baixar_expressao(&a.alvo);
                    let valor = self.baixar_expressao_com_tipo(&a.valor, &alvo.tipo);
                    Some(InstrucaoIr::Atribuicao { alvo, valor })
                },
                Instrucao::Retorno(r) => {
                    let esperado = self.retorno_atual.clone();
                    Some(InstrucaoIr::Retorno(r.valor.as_ref().map(|v| self.baixar_expressao_com_tipo(v, &esperado))))
                },
                Instrucao::Exibicao(e) => Some(InstrucaoIr::Exibir(self.baixar_expressao(&e.valor))),
                Instrucao::EscritaArquivo(e) => Some(InstrucaoIr::EscreverArquivo {
                    caminho: self.baixar_expressao(&e.caminho),
                    conteudo: self.baixar_expressao(&e.conteudo),
                }),
                Instrucao::Condicional(c) => {
                    let condicao = self.baixar_expressao(&c.condicao);
                    let corpo = self.baixar_bloco(&c.corpo);
                    let alternativa = c.alternativa.as_ref().map(|b| self.baixar_bloco(b));
                    Some(InstrucaoIr::Se { condicao, corpo, alternativa })
                }
                Instrucao::Enquanto(e) => {
                    let condicao = self.baixar_expressao(&e.condicao);
                    self.profundidade_lacos += 1;
                    let corpo = self.baixar_bloco(&e.corpo);
                    self.profundidade_lacos -= 1;
                    Some(InstrucaoIr::Enquanto { condicao, corpo })
                }
                Instrucao::Para(p) => {
                    let iteravel = self.baixar_expressao(&p.iteravel);
                    let tipo_variavel = match &iteravel.tipo {
                        TipoIr::Lista(elemento) => (**elemento).clone(),
                        TipoIr::Texto => TipoIr::Caractere,
                        _ => TipoIr::Desconhecido,
                    };
                    self.profundidade_lacos += 1;
                    self.escopos.push(HashMap::new());
                    self.declarar_local(&p.variavel, tipo_variavel.clone(), p.intervalo);
                    let instrucoes = p.corpo.instrucoes.iter().filter_map(|i| self.baixar_instrucao(i)).collect();
                    let _ = self.escopos.pop();
                    self.profundidade_lacos -= 1;
                    Some(InstrucaoIr::Para {
                        variavel: p.variavel.clone(),
                        tipo_variavel,
                        iteravel,
                        corpo: BlocoIr { instrucoes },
                    })
                }
                Instrucao::Combinar(c) => {
                    let valor = self.baixar_expressao(&c.valor);
                    let casos = c.casos.iter().map(|caso| CasoIr {
                        valor: self.baixar_expressao(&caso.valor),
                        corpo: self.baixar_bloco(&caso.corpo),
                    }).collect();
                    let padrao = c.padrao.as_ref().map(|b| self.baixar_bloco(b));
                    Some(InstrucaoIr::Combinar { valor, casos, padrao })
                }
                Instrucao::Parar(_) => {
                    if self.profundidade_lacos == 0 {
                        self.erro("CG002", "parar fora de um laco.", intervalo_instrucao(instrucao));
                    }
                    Some(InstrucaoIr::Parar)
                }
                Instrucao::Continuar(_) => {
                    if self.profundidade_lacos == 0 {
                        self.erro("CG003", "continuar fora de um laco.", intervalo_instrucao(instrucao));
                    }
                    Some(InstrucaoIr::Continuar)
                }
                Instrucao::Bloco(b) => Some(InstrucaoIr::Bloco(self.baixar_bloco(b))),
                Instrucao::Expressao(e) => Some(InstrucaoIr::Expressao(self.baixar_expressao(e))),
            }
        }

        fn baixar_expressao(&mut self, expressao: &Expressao) -> ExpressaoIr {
            let tipo = self.inferir_tipo(expressao);
            let valor = match &expressao.tipo {
                ExpressaoTipo::Literal(literal) => ExpressaoIrTipo::Constante(match literal {
                    Literal::Inteiro(v) => ConstanteIr::Inteiro(*v),
                    Literal::Decimal(v) => ConstanteIr::Decimal(*v),
                    Literal::Texto(v) => ConstanteIr::Texto(v.clone()),
                    Literal::Caractere(v) => ConstanteIr::Caractere(*v),
                    Literal::Booleano(v) => ConstanteIr::Booleano(*v),
                    Literal::Nulo => ConstanteIr::Nulo,
                }),
                ExpressaoTipo::Identificador(nome) => {
                    ExpressaoIrTipo::Variavel(self.resolver_nome(nome))
                },
                ExpressaoTipo::Unaria { operador, operando } => ExpressaoIrTipo::Unaria {
                    operador: format!("{operador:?}"),
                    operando: Box::new(self.baixar_expressao(operando)),
                },
                ExpressaoTipo::Binaria { esquerda, operador, direita } => ExpressaoIrTipo::Binaria {
                    esquerda: Box::new(self.baixar_expressao(esquerda)),
                    operador: format!("{operador:?}"),
                    direita: Box::new(self.baixar_expressao(direita)),
                },
                ExpressaoTipo::Chamada { chamada, argumentos } => {
                    let nome = nome_referencia(chamada)
                        .map(|nome| self.resolver_nome(&nome))
                        .unwrap_or_else(|| "<expressao>".to_string());
                    let parametros = self.simbolos.funcoes.get(&nome)
                        .map(|assinatura| assinatura.parametros.clone())
                        .unwrap_or_default();
                    let argumentos_ir = argumentos.iter().enumerate().map(|(indice, argumento)| {
                        if let Some(tipo) = parametros.get(indice) {
                            let tipo = self.resolver_tipo(tipo);
                            self.baixar_expressao_com_tipo(argumento, &tipo)
                        } else {
                            self.baixar_expressao(argumento)
                        }
                    }).collect();
                    ExpressaoIrTipo::Chamada { nome, argumentos: argumentos_ir }
                }
                ExpressaoTipo::AcessoMembro { objeto, membro } => {
                    let mut objeto_ir = self.baixar_expressao(objeto);
                    if let ExpressaoTipo::Identificador(nome_enum) = &objeto.tipo {
                        let qualificado = self.resolver_nome(nome_enum);
                        if self.simbolos.enumeracoes.get(&qualificado)
                            .is_some_and(|variantes| variantes.iter().any(|variante| variante == membro))
                        {
                            objeto_ir.tipo = TipoIr::Nomeado(qualificado);
                        }
                    }
                    ExpressaoIrTipo::AcessoCampo {
                        objeto: Box::new(objeto_ir),
                        campo: membro.clone(),
                    }
                },
                ExpressaoTipo::AcessoIndice { objeto, indice } => ExpressaoIrTipo::AcessoIndice {
                    objeto: Box::new(self.baixar_expressao(objeto)),
                    indice: Box::new(self.baixar_expressao(indice)),
                },
                ExpressaoTipo::Lista(valores) => ExpressaoIrTipo::Lista(
                    valores
                        .iter()
                        .map(|valor| {
                            if matches!(
                                &valor.tipo,
                                ExpressaoTipo::ConstrutorEstrutura { .. } | ExpressaoTipo::Agrupada(_)
                            ) {
                                let tipo_valor = self.inferir_tipo(valor);
                                self.baixar_expressao_com_tipo(valor, &tipo_valor)
                            } else {
                                self.baixar_expressao(valor)
                            }
                        })
                        .collect(),
                ),
                ExpressaoTipo::ConstrutorEstrutura { nome, campos } => ExpressaoIrTipo::Estrutura {
                    nome: self.resolver_nome(nome),
                    campos: campos.iter().map(|c| (c.nome.clone(), self.baixar_expressao(&c.valor))).collect(),
                },
                ExpressaoTipo::LeituraArquivo { caminho } => ExpressaoIrTipo::LerArquivo(Box::new(self.baixar_expressao(caminho))),
                ExpressaoTipo::ArgumentosCli => ExpressaoIrTipo::ArgumentosCli,
                ExpressaoTipo::Agrupada(valor) => return self.baixar_expressao(valor),
            };
            ExpressaoIr { tipo, intervalo: expressao.intervalo, valor }
        }

        fn baixar_expressao_com_tipo(
            &mut self,
            expressao: &Expressao,
            esperado: &TipoIr,
        ) -> ExpressaoIr {
            if let ExpressaoTipo::Agrupada(valor) = &expressao.tipo {
                return self.baixar_expressao_com_tipo(valor, esperado);
            }
            let mut resultado = self.baixar_expressao(expressao);
            if let (
                ExpressaoTipo::ConstrutorEstrutura { nome, campos },
                ExpressaoIrTipo::Estrutura { campos: campos_ir, .. },
            ) = (&expressao.tipo, &mut resultado.valor) {
                let nome_tipo = match esperado {
                    TipoIr::Nomeado(nome) => nome.clone(),
                    _ => match &resultado.tipo {
                        TipoIr::Nomeado(nome) => nome.clone(),
                        _ => self.resolver_nome(nome),
                    },
                };
                let definicao = self.buscar_estrutura(&nome_tipo).cloned();
                if let Some(definicao) = definicao {
                    for (campo, (_, valor_ir)) in campos.iter().zip(campos_ir.iter_mut()) {
                        if let Some(tipo_campo) = definicao.get(&campo.nome)
                            && matches!(
                                &campo.valor.tipo,
                                ExpressaoTipo::Lista(_)
                                    | ExpressaoTipo::Agrupada(_)
                                    | ExpressaoTipo::ConstrutorEstrutura { .. }
                            )
                        {
                            let tipo_campo = self.resolver_tipo(tipo_campo);
                            *valor_ir = self.baixar_expressao_com_tipo(&campo.valor, &tipo_campo);
                        }
                    }
                }
                if *esperado == TipoIr::Desconhecido {
                    resultado.tipo = TipoIr::Nomeado(nome_tipo);
                } else {
                    resultado.tipo = esperado.clone();
                }
                return resultado;
            }
            match (&expressao.tipo, &mut resultado.valor, esperado) {
                (
                    ExpressaoTipo::Lista(valores),
                    ExpressaoIrTipo::Lista(valores_ir),
                    TipoIr::Lista(elemento),
                ) => {
                    for (valor, valor_ir) in valores.iter().zip(valores_ir.iter_mut()) {
                        *valor_ir = self.baixar_expressao_com_tipo(valor, elemento);
                    }
                    resultado.tipo = esperado.clone();
                }
                (
                    ExpressaoTipo::Chamada { .. },
                    _,
                    _,
                ) => {
                    resultado.tipo = esperado.clone();
                }
                (
                    ExpressaoTipo::Literal(Literal::Inteiro(_)),
                    _,
                    TipoIr::Inteiro { .. },
                )
                | (
                    ExpressaoTipo::Literal(Literal::Decimal(_)),
                    _,
                    TipoIr::Decimal { .. },
                ) => {
                    resultado.tipo = esperado.clone();
                }
                (
                    ExpressaoTipo::Binaria {
                        operador:
                            OperadorBinario::Soma
                            | OperadorBinario::Subtracao
                            | OperadorBinario::Multiplicacao
                            | OperadorBinario::Divisao
                            | OperadorBinario::Modulo,
                        esquerda,
                        direita,
                    },
                    ExpressaoIrTipo::Binaria {
                        esquerda: esquerda_ir,
                        direita: direita_ir,
                        ..
                    },
                    TipoIr::Inteiro { .. } | TipoIr::Decimal { .. },
                ) => {
                    **esquerda_ir = self.baixar_expressao_com_tipo(esquerda, esperado);
                    **direita_ir = self.baixar_expressao_com_tipo(direita, esperado);
                    resultado.tipo = esperado.clone();
                }
                (
                    ExpressaoTipo::Unaria {
                        operador: OperadorUnario::Positivo | OperadorUnario::Negativo,
                        operando,
                    },
                    ExpressaoIrTipo::Unaria {
                        operando: operando_ir,
                        ..
                    },
                    TipoIr::Inteiro { .. } | TipoIr::Decimal { .. },
                ) => {
                    **operando_ir = self.baixar_expressao_com_tipo(operando, esperado);
                    resultado.tipo = esperado.clone();
                }
                _ => {}
            }
            resultado
        }

        fn inferir_tipo(&self, expressao: &Expressao) -> TipoIr {
            match &expressao.tipo {
                ExpressaoTipo::Literal(literal) => match literal {
                    Literal::Inteiro(_) => TipoIr::Inteiro { sinalizado: true, largura: 32 },
                    Literal::Decimal(_) => TipoIr::Decimal { largura: 64 },
                    Literal::Texto(_) => TipoIr::Texto,
                    Literal::Caractere(_) => TipoIr::Caractere,
                    Literal::Booleano(_) => TipoIr::Booleano,
                    Literal::Nulo => TipoIr::Nulo,
                },
                ExpressaoTipo::Identificador(nome) => {
                    let qualificado = self.resolver_nome(nome);
                    self.buscar_local(nome)
                        .or_else(|| self.simbolos.globais.get(nome).cloned())
                        .or_else(|| self.simbolos.globais.get(&qualificado).cloned())
                        .map(|tipo| self.resolver_tipo(&tipo))
                        .unwrap_or(TipoIr::Desconhecido)
                },
                ExpressaoTipo::Unaria { operador, operando } => {
                    if *operador == OperadorUnario::Nao { TipoIr::Booleano } else { self.inferir_tipo(operando) }
                }
                ExpressaoTipo::Binaria { operador, esquerda, direita } => {
                    match operador {
                        OperadorBinario::Igual | OperadorBinario::Diferente | OperadorBinario::Menor |
                        OperadorBinario::Maior | OperadorBinario::MenorOuIgual | OperadorBinario::MaiorOuIgual |
                        OperadorBinario::E | OperadorBinario::Ou => TipoIr::Booleano,
                        _ => {
                            let a = self.inferir_tipo(esquerda);
                            let b = self.inferir_tipo(direita);
                            if a == TipoIr::Desconhecido { b } else { a }
                        }
                    }
                }
                ExpressaoTipo::Chamada { chamada, .. } => {
                    nome_referencia(chamada)
                        .map(|nome| self.resolver_nome(&nome))
                        .and_then(|nome| self.simbolos.funcoes.get(&nome).map(|f| self.resolver_tipo(&f.retorno)))
                        .unwrap_or(TipoIr::Desconhecido)
                }
                ExpressaoTipo::AcessoMembro { objeto, membro } => {
                    if let ExpressaoTipo::Identificador(nome_enum) = &objeto.tipo {
                        let qualificado = self.resolver_nome(nome_enum);
                        if self.simbolos.enumeracoes.get(&qualificado)
                            .is_some_and(|variantes| variantes.iter().any(|variante| variante == membro))
                        {
                            return TipoIr::Nomeado(qualificado);
                        }
                    }
                    let nome_tipo = self.inferir_tipo(objeto);
                    match nome_tipo {
                        TipoIr::Nomeado(nome) => {
                            let qualificado = self.resolver_nome(&nome);
                            self.buscar_estrutura(&qualificado)
                                .or_else(|| self.buscar_estrutura(&nome))
                                .and_then(|campos| campos.get(membro))
                                .map(|tipo| self.resolver_tipo(tipo))
                                .unwrap_or(TipoIr::Desconhecido)
                        },
                        _ => TipoIr::Desconhecido,
                    }
                }
                ExpressaoTipo::AcessoIndice { objeto, .. } => match self.inferir_tipo(objeto) {
                    TipoIr::Lista(elemento) => *elemento,
                    TipoIr::Texto => TipoIr::Caractere,
                    _ => TipoIr::Desconhecido,
                },
                ExpressaoTipo::Lista(valores) => valores.first().map(|v| TipoIr::Lista(Box::new(self.inferir_tipo(v)))).unwrap_or(TipoIr::Lista(Box::new(TipoIr::Desconhecido))),
                ExpressaoTipo::ConstrutorEstrutura { nome, .. } => {
                    TipoIr::Nomeado(self.resolver_nome(nome))
                },
                ExpressaoTipo::LeituraArquivo { .. } => TipoIr::Texto,
                ExpressaoTipo::ArgumentosCli => TipoIr::Lista(Box::new(TipoIr::Texto)),
                ExpressaoTipo::Agrupada(valor) => self.inferir_tipo(valor),
            }
        }

        fn declarar_local(&mut self, nome: &str, tipo: TipoIr, intervalo: Intervalo) {
            let duplicado = self.escopos.last().is_some_and(|escopo| escopo.contains_key(nome));
            if duplicado {
                self.erro("CG004", format!("Simbolo local '{nome}' declarado mais de uma vez."), intervalo);
            } else if let Some(escopo) = self.escopos.last_mut() {
                escopo.insert(nome.to_string(), tipo);
            }
        }

        fn buscar_local(&self, nome: &str) -> Option<TipoIr> {
            self.escopos.iter().rev().find_map(|escopo| escopo.get(nome).cloned())
        }
    }

    fn nome_referencia(expressao: &Expressao) -> Option<String> {
        match &expressao.tipo {
            ExpressaoTipo::Identificador(nome) => Some(nome.clone()),
            ExpressaoTipo::AcessoMembro { objeto, membro } => nome_referencia(objeto).map(|n| format!("{n}.{membro}")),
            ExpressaoTipo::Agrupada(valor) => nome_referencia(valor),
            _ => None,
        }
    }

    fn intervalo_declaracao(declaracao: &Declaracao) -> Intervalo {
        match declaracao {
            Declaracao::Importacao(x) => x.intervalo,
            Declaracao::Modulo(x) => x.intervalo,
            Declaracao::Variavel(x) => x.intervalo,
            Declaracao::Constante(x) => x.intervalo,
            Declaracao::Estrutura(x) => x.intervalo,
            Declaracao::Enumeracao(x) => x.intervalo,
            Declaracao::Funcao(x) => x.intervalo,
        }
    }

    fn intervalo_instrucao(instrucao: &Instrucao) -> Intervalo {
        match instrucao {
            Instrucao::Declaracao(d) => intervalo_declaracao(d),
            Instrucao::Atribuicao(x) => x.intervalo,
            Instrucao::Retorno(x) => x.intervalo,
            Instrucao::Exibicao(x) => x.intervalo,
            Instrucao::EscritaArquivo(x) => x.intervalo,
            Instrucao::Condicional(x) => x.intervalo,
            Instrucao::Enquanto(x) => x.intervalo,
            Instrucao::Para(x) => x.intervalo,
            Instrucao::Combinar(x) => x.intervalo,
            Instrucao::Parar(x) | Instrucao::Continuar(x) => *x,
            Instrucao::Bloco(x) => x.intervalo,
            Instrucao::Expressao(x) => x.intervalo,
        }
    }
}

pub mod validacao {
    use super::ir::*;
    use std::collections::HashSet;

    #[derive(Clone, Debug, PartialEq, Eq)]
    pub struct ErroValidacaoIr {
        pub codigo: &'static str,
        pub mensagem: String,
    }

    pub fn validar(programa: &ProgramaIr) -> Vec<ErroValidacaoIr> {
        let mut erros = Vec::new();
        let mut nomes = HashSet::new();
        for declaracao in &programa.declaracoes {
            let nome = match declaracao {
                DeclaracaoIr::VariavelGlobal { nome, .. } |
                DeclaracaoIr::Estrutura { nome, .. } |
                DeclaracaoIr::Enumeracao { nome, .. } => nome,
            };
            if !nomes.insert(nome.clone()) {
                erros.push(ErroValidacaoIr { codigo: "IR001", mensagem: format!("Declaracao global duplicada: '{nome}'.") });
            }
            match declaracao {
                DeclaracaoIr::Estrutura { campos, .. } => {
                    let mut campos_vistos = HashSet::new();
                    for campo in campos {
                        if !campos_vistos.insert(campo.nome.clone()) {
                            erros.push(ErroValidacaoIr { codigo: "IR002", mensagem: format!("Campo duplicado: '{}'.", campo.nome) });
                        }
                        validar_tipo(&campo.tipo, &mut erros);
                    }
                }
                DeclaracaoIr::VariavelGlobal { tipo, valor, .. } => {
                    validar_tipo(tipo, &mut erros);
                    validar_expressao(valor, &mut erros);
                    if !tipos_compativeis(tipo, &valor.tipo) {
                        erros.push(ErroValidacaoIr { codigo: "IR003", mensagem: format!("Tipo do inicializador global nao corresponde ao tipo declarado para '{nome}'.") });
                    }
                }
                DeclaracaoIr::Enumeracao { variantes, .. } => {
                    let mut vistos = HashSet::new();
                    for variante in variantes {
                        if !vistos.insert(variante.clone()) {
                            erros.push(ErroValidacaoIr { codigo: "IR004", mensagem: format!("Variante duplicada: '{variante}'.") });
                        }
                    }
                }
            }
        }
        for funcao in &programa.funcoes {
            if !nomes.insert(funcao.nome.clone()) {
                erros.push(ErroValidacaoIr { codigo: "IR005", mensagem: format!("Simbolo global duplicado: '{}'.", funcao.nome) });
            }
            let mut parametros = HashSet::new();
            for parametro in &funcao.parametros {
                if !parametros.insert(parametro.nome.clone()) {
                    erros.push(ErroValidacaoIr { codigo: "IR006", mensagem: format!("Parametro duplicado em '{}': '{}'.", funcao.nome, parametro.nome) });
                }
                validar_tipo(&parametro.tipo, &mut erros);
            }
            validar_tipo(&funcao.retorno, &mut erros);
            validar_bloco(&funcao.corpo, 0, &mut erros);
        }
        erros
    }

    fn tipos_compativeis(a: &TipoIr, b: &TipoIr) -> bool {
        a == b || *a == TipoIr::Desconhecido || *b == TipoIr::Desconhecido ||
            matches!((a, b), (TipoIr::Inteiro { .. }, TipoIr::Inteiro { .. }) | (TipoIr::Decimal { .. }, TipoIr::Decimal { .. }))
    }

    fn validar_tipo(tipo: &TipoIr, erros: &mut Vec<ErroValidacaoIr>) {
        if *tipo == TipoIr::Desconhecido {
            erros.push(ErroValidacaoIr { codigo: "IR007", mensagem: "Tipo nao resolvido na representacao intermediaria.".to_string() });
        }
        if let TipoIr::Lista(elemento) = tipo {
            validar_tipo(elemento, erros);
        }
    }

    fn validar_expressao(expressao: &ExpressaoIr, erros: &mut Vec<ErroValidacaoIr>) {
        let inicio_erros = erros.len();
        validar_tipo(&expressao.tipo, erros);
        let detalhe = match &expressao.valor {
            ExpressaoIrTipo::AcessoCampo { objeto, campo } => {
                format!(" Campo '{campo}' sobre tipo {:?}.", objeto.tipo)
            }
            ExpressaoIrTipo::AcessoIndice { objeto, .. } => {
                format!(" Indice sobre tipo {:?}.", objeto.tipo)
            }
            ExpressaoIrTipo::Variavel(nome) => format!(" Variavel '{nome}'."),
            _ => String::new(),
        };
        for erro in &mut erros[inicio_erros..] {
            erro.mensagem = format!(
                "{}{} (linha {}, coluna {}).",
                erro.mensagem.trim_end_matches('.'),
                detalhe,
                expressao.intervalo.inicio.linha,
                expressao.intervalo.inicio.coluna
            );
        }
        match &expressao.valor {
            ExpressaoIrTipo::Unaria { operando, .. } | ExpressaoIrTipo::LerArquivo(operando) => validar_expressao(operando, erros),
            ExpressaoIrTipo::Binaria { esquerda, direita, .. } => {
                validar_expressao(esquerda, erros);
                validar_expressao(direita, erros);
            }
            ExpressaoIrTipo::Chamada { argumentos, .. } | ExpressaoIrTipo::Lista(argumentos) => {
                for argumento in argumentos { validar_expressao(argumento, erros); }
            }
            ExpressaoIrTipo::AcessoCampo { objeto, .. } => validar_expressao(objeto, erros),
            ExpressaoIrTipo::AcessoIndice { objeto, indice } => {
                validar_expressao(objeto, erros);
                validar_expressao(indice, erros);
            }
            ExpressaoIrTipo::Estrutura { campos, .. } => {
                for (_, valor) in campos { validar_expressao(valor, erros); }
            }
            ExpressaoIrTipo::Constante(_) | ExpressaoIrTipo::Variavel(_) | ExpressaoIrTipo::ArgumentosCli => {}
        }
    }

    fn validar_bloco(bloco: &BlocoIr, lacos: usize, erros: &mut Vec<ErroValidacaoIr>) {
        for instrucao in &bloco.instrucoes {
            match instrucao {
                InstrucaoIr::DeclaracaoLocal { tipo, valor, .. } => {
                    validar_tipo(tipo, erros);
                    validar_expressao(valor, erros);
                    if !tipos_compativeis(tipo, &valor.tipo) {
                        erros.push(ErroValidacaoIr { codigo: "IR008", mensagem: "Tipo do inicializador local incompativel.".to_string() });
                    }
                }
                InstrucaoIr::Atribuicao { alvo, valor } => {
                    validar_expressao(alvo, erros);
                    validar_expressao(valor, erros);
                    if !tipos_compativeis(&alvo.tipo, &valor.tipo) {
                        erros.push(ErroValidacaoIr { codigo: "IR009", mensagem: "Atribuicao com tipos incompativeis.".to_string() });
                    }
                }
                InstrucaoIr::Retorno(valor) => if let Some(valor) = valor { validar_expressao(valor, erros); },
                InstrucaoIr::Exibir(valor) | InstrucaoIr::Expressao(valor) => validar_expressao(valor, erros),
                InstrucaoIr::EscreverArquivo { caminho, conteudo } => {
                    validar_expressao(caminho, erros);
                    validar_expressao(conteudo, erros);
                }
                InstrucaoIr::Se { condicao, corpo, alternativa } => {
                    validar_expressao(condicao, erros);
                    if condicao.tipo != TipoIr::Booleano && condicao.tipo != TipoIr::Desconhecido {
                        erros.push(ErroValidacaoIr { codigo: "IR010", mensagem: "Condicao de se nao possui tipo booleano.".to_string() });
                    }
                    validar_bloco(corpo, lacos, erros);
                    if let Some(bloco) = alternativa { validar_bloco(bloco, lacos, erros); }
                }
                InstrucaoIr::Enquanto { condicao, corpo } => {
                    validar_expressao(condicao, erros);
                    if condicao.tipo != TipoIr::Booleano && condicao.tipo != TipoIr::Desconhecido {
                        erros.push(ErroValidacaoIr { codigo: "IR011", mensagem: "Condicao de enquanto nao possui tipo booleano.".to_string() });
                    }
                    validar_bloco(corpo, lacos + 1, erros);
                }
                InstrucaoIr::Para { tipo_variavel, iteravel, corpo, .. } => {
                    validar_tipo(tipo_variavel, erros);
                    validar_expressao(iteravel, erros);
                    validar_bloco(corpo, lacos + 1, erros);
                }
                InstrucaoIr::Combinar { valor, casos, padrao } => {
                    validar_expressao(valor, erros);
                    for caso in casos {
                        validar_expressao(&caso.valor, erros);
                        validar_bloco(&caso.corpo, lacos, erros);
                    }
                    if let Some(bloco) = padrao { validar_bloco(bloco, lacos, erros); }
                }
                InstrucaoIr::Parar | InstrucaoIr::Continuar if lacos == 0 => {
                    erros.push(ErroValidacaoIr { codigo: "IR012", mensagem: "Controle de laco fora de um laco.".to_string() });
                }
                InstrucaoIr::Parar | InstrucaoIr::Continuar => {}
                InstrucaoIr::Bloco(bloco) => validar_bloco(bloco, lacos, erros),
            }
        }
    }
}

pub mod otimizacao {
    use super::ir::*;

    pub fn otimizar(programa: &mut ProgramaIr) {
        for declaracao in &mut programa.declaracoes {
            if let DeclaracaoIr::VariavelGlobal { valor, .. } = declaracao {
                otimizar_expressao(valor);
            }
        }
        for funcao in &mut programa.funcoes {
            otimizar_bloco(&mut funcao.corpo);
        }
    }

    fn otimizar_bloco(bloco: &mut BlocoIr) {
        let mut resultado = Vec::new();
        for mut instrucao in std::mem::take(&mut bloco.instrucoes) {
            match &mut instrucao {
                InstrucaoIr::DeclaracaoLocal { valor, .. } => otimizar_expressao(valor),
                InstrucaoIr::Atribuicao { alvo, valor } => {
                    otimizar_expressao(alvo);
                    otimizar_expressao(valor);
                }
                InstrucaoIr::Retorno(Some(valor)) | InstrucaoIr::Exibir(valor) | InstrucaoIr::Expressao(valor) => otimizar_expressao(valor),
                InstrucaoIr::EscreverArquivo { caminho, conteudo } => {
                    otimizar_expressao(caminho);
                    otimizar_expressao(conteudo);
                }
                InstrucaoIr::Se { condicao, corpo, alternativa } => {
                    otimizar_expressao(condicao);
                    otimizar_bloco(corpo);
                    if let Some(bloco) = alternativa { otimizar_bloco(bloco); }
                }
                InstrucaoIr::Enquanto { condicao, corpo } => {
                    otimizar_expressao(condicao);
                    otimizar_bloco(corpo);
                }
                InstrucaoIr::Para { iteravel, corpo, .. } => {
                    otimizar_expressao(iteravel);
                    otimizar_bloco(corpo);
                }
                InstrucaoIr::Combinar { valor, casos, padrao } => {
                    otimizar_expressao(valor);
                    for caso in casos { otimizar_expressao(&mut caso.valor); otimizar_bloco(&mut caso.corpo); }
                    if let Some(bloco) = padrao { otimizar_bloco(bloco); }
                }
                InstrucaoIr::Bloco(bloco) => otimizar_bloco(bloco),
                InstrucaoIr::Retorno(None) | InstrucaoIr::Parar | InstrucaoIr::Continuar => {}
            }
            if let InstrucaoIr::Se { condicao, corpo, alternativa } = &instrucao
                && let ExpressaoIrTipo::Constante(ConstanteIr::Booleano(valor)) = &condicao.valor
            {
                if *valor {
                    resultado.extend(corpo.instrucoes.clone());
                } else if let Some(bloco) = alternativa {
                    resultado.extend(bloco.instrucoes.clone());
                }
                continue;
            }
            if let InstrucaoIr::Enquanto { condicao, .. } = &instrucao
                && matches!(&condicao.valor, ExpressaoIrTipo::Constante(ConstanteIr::Booleano(false)))
            {
                continue;
            }
            if matches!(&instrucao, InstrucaoIr::Expressao(e) if expressao_pura(e)) {
                continue;
            }
            let termina = matches!(&instrucao, InstrucaoIr::Retorno(_) | InstrucaoIr::Parar | InstrucaoIr::Continuar);
            resultado.push(instrucao);
            if termina { break; }
        }
        bloco.instrucoes = resultado;
    }

    fn expressao_pura(expressao: &ExpressaoIr) -> bool {
        match &expressao.valor {
            ExpressaoIrTipo::Chamada { .. } | ExpressaoIrTipo::LerArquivo(_) | ExpressaoIrTipo::ArgumentosCli => false,
            ExpressaoIrTipo::Unaria { operando, .. } | ExpressaoIrTipo::AcessoCampo { objeto: operando, .. } => expressao_pura(operando),
            ExpressaoIrTipo::Binaria { esquerda, direita, .. } => expressao_pura(esquerda) && expressao_pura(direita),
            ExpressaoIrTipo::AcessoIndice { objeto, indice } => expressao_pura(objeto) && expressao_pura(indice),
            ExpressaoIrTipo::Lista(valores) => valores.iter().all(expressao_pura),
            ExpressaoIrTipo::Estrutura { campos, .. } => campos.iter().all(|(_, v)| expressao_pura(v)),
            ExpressaoIrTipo::Constante(_) | ExpressaoIrTipo::Variavel(_) => true,
        }
    }

    fn otimizar_expressao(expressao: &mut ExpressaoIr) {
        match &mut expressao.valor {
            ExpressaoIrTipo::Unaria { operador, operando } => {
                otimizar_expressao(operando);
                let constante = match &operando.valor {
                    ExpressaoIrTipo::Constante(valor) => calcular_unaria(valor, operador),
                    _ => None,
                };
                if let Some(valor) = constante {
                    expressao.valor = ExpressaoIrTipo::Constante(valor);
                }
            }
            ExpressaoIrTipo::LerArquivo(operando) => otimizar_expressao(operando),
            ExpressaoIrTipo::Binaria { esquerda, direita, operador } => {
                otimizar_expressao(esquerda);
                otimizar_expressao(direita);
                if let (ExpressaoIrTipo::Constante(a), ExpressaoIrTipo::Constante(b)) = (&esquerda.valor, &direita.valor)
                    && let Some(valor) = calcular_constante(a, operador, b)
                {
                    expressao.valor = ExpressaoIrTipo::Constante(valor);
                }
            }
            ExpressaoIrTipo::Chamada { argumentos, .. } | ExpressaoIrTipo::Lista(argumentos) => {
                for argumento in argumentos { otimizar_expressao(argumento); }
            }
            ExpressaoIrTipo::AcessoCampo { objeto, .. } => otimizar_expressao(objeto),
            ExpressaoIrTipo::AcessoIndice { objeto, indice } => {
                otimizar_expressao(objeto);
                otimizar_expressao(indice);
            }
            ExpressaoIrTipo::Estrutura { campos, .. } => for (_, valor) in campos { otimizar_expressao(valor); },
            ExpressaoIrTipo::Constante(_) | ExpressaoIrTipo::Variavel(_) | ExpressaoIrTipo::ArgumentosCli => {}
        }
    }

    fn calcular_unaria(valor: &ConstanteIr, operador: &str) -> Option<ConstanteIr> {
        match (operador, valor) {
            ("Nao", ConstanteIr::Booleano(valor)) => Some(ConstanteIr::Booleano(!*valor)),
            ("Negativo", ConstanteIr::Inteiro(valor)) => valor.checked_neg().map(ConstanteIr::Inteiro),
            ("Negativo", ConstanteIr::Decimal(valor)) => Some(ConstanteIr::Decimal(-*valor)),
            ("Positivo", valor) => Some(valor.clone()),
            _ => None,
        }
    }

    fn calcular_constante(a: &ConstanteIr, operador: &str, b: &ConstanteIr) -> Option<ConstanteIr> {
        match (a, operador, b) {
            (ConstanteIr::Inteiro(x), "Soma", ConstanteIr::Inteiro(y)) => x.checked_add(*y).map(ConstanteIr::Inteiro),
            (ConstanteIr::Inteiro(x), "Subtracao", ConstanteIr::Inteiro(y)) => x.checked_sub(*y).map(ConstanteIr::Inteiro),
            (ConstanteIr::Inteiro(x), "Multiplicacao", ConstanteIr::Inteiro(y)) => x.checked_mul(*y).map(ConstanteIr::Inteiro),
            (ConstanteIr::Inteiro(x), "Divisao", ConstanteIr::Inteiro(y)) if *y != 0 => x.checked_div(*y).map(ConstanteIr::Inteiro),
            (ConstanteIr::Inteiro(x), "Modulo", ConstanteIr::Inteiro(y)) if *y != 0 => x.checked_rem(*y).map(ConstanteIr::Inteiro),
            (ConstanteIr::Decimal(x), "Soma", ConstanteIr::Decimal(y)) => Some(ConstanteIr::Decimal(*x + *y)),
            (ConstanteIr::Decimal(x), "Subtracao", ConstanteIr::Decimal(y)) => Some(ConstanteIr::Decimal(*x - *y)),
            (ConstanteIr::Decimal(x), "Multiplicacao", ConstanteIr::Decimal(y)) => Some(ConstanteIr::Decimal(*x * *y)),
            (ConstanteIr::Decimal(x), "Divisao", ConstanteIr::Decimal(y)) if *y != 0.0 => Some(ConstanteIr::Decimal(*x / *y)),
            (ConstanteIr::Decimal(x), "Modulo", ConstanteIr::Decimal(y)) if *y != 0.0 => Some(ConstanteIr::Decimal(*x % *y)),
            (ConstanteIr::Decimal(x), "Igual", ConstanteIr::Decimal(y)) => Some(ConstanteIr::Booleano(x == y)),
            (ConstanteIr::Decimal(x), "Diferente", ConstanteIr::Decimal(y)) => Some(ConstanteIr::Booleano(x != y)),
            (ConstanteIr::Decimal(x), "Menor", ConstanteIr::Decimal(y)) => Some(ConstanteIr::Booleano(x < y)),
            (ConstanteIr::Decimal(x), "Maior", ConstanteIr::Decimal(y)) => Some(ConstanteIr::Booleano(x > y)),
            (ConstanteIr::Decimal(x), "MenorOuIgual", ConstanteIr::Decimal(y)) => Some(ConstanteIr::Booleano(x <= y)),
            (ConstanteIr::Decimal(x), "MaiorOuIgual", ConstanteIr::Decimal(y)) => Some(ConstanteIr::Booleano(x >= y)),
            (ConstanteIr::Texto(x), "Igual", ConstanteIr::Texto(y)) => Some(ConstanteIr::Booleano(x == y)),
            (ConstanteIr::Texto(x), "Diferente", ConstanteIr::Texto(y)) => Some(ConstanteIr::Booleano(x != y)),
            (ConstanteIr::Caractere(x), "Igual", ConstanteIr::Caractere(y)) => Some(ConstanteIr::Booleano(x == y)),
            (ConstanteIr::Caractere(x), "Diferente", ConstanteIr::Caractere(y)) => Some(ConstanteIr::Booleano(x != y)),
            (ConstanteIr::Booleano(x), "E", ConstanteIr::Booleano(y)) => Some(ConstanteIr::Booleano(*x && *y)),
            (ConstanteIr::Booleano(x), "Ou", ConstanteIr::Booleano(y)) => Some(ConstanteIr::Booleano(*x || *y)),
            (ConstanteIr::Inteiro(x), "Igual", ConstanteIr::Inteiro(y)) => Some(ConstanteIr::Booleano(x == y)),
            (ConstanteIr::Inteiro(x), "Diferente", ConstanteIr::Inteiro(y)) => Some(ConstanteIr::Booleano(x != y)),
            (ConstanteIr::Inteiro(x), "Menor", ConstanteIr::Inteiro(y)) => Some(ConstanteIr::Booleano(x < y)),
            (ConstanteIr::Inteiro(x), "Maior", ConstanteIr::Inteiro(y)) => Some(ConstanteIr::Booleano(x > y)),
            (ConstanteIr::Inteiro(x), "MenorOuIgual", ConstanteIr::Inteiro(y)) => Some(ConstanteIr::Booleano(x <= y)),
            (ConstanteIr::Inteiro(x), "MaiorOuIgual", ConstanteIr::Inteiro(y)) => Some(ConstanteIr::Booleano(x >= y)),
            (ConstanteIr::Booleano(x), "Igual", ConstanteIr::Booleano(y)) => Some(ConstanteIr::Booleano(x == y)),
            (ConstanteIr::Booleano(x), "Diferente", ConstanteIr::Booleano(y)) => Some(ConstanteIr::Booleano(x != y)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::baixar::baixar;
    use super::ir::*;
    use super::otimizacao::otimizar;
    use super::validacao::validar;
    use crate::parser;

    fn compilar(codigo: &str) -> ProgramaIr {
        let ast = parser::analisar(codigo).expect("programa de teste deve ser analisado");
        let resultado = baixar(&ast);
        assert!(resultado.valido(), "{:?}", resultado.erros);
        resultado.programa.expect("IR deve existir")
    }

    #[test]
    fn resolve_tipos_importados_em_campos_de_estruturas() {
        let ast = parser::analisar(
            "modulo tipos: { publico estrutura Programa: { valor: i32; }; }; modulo consumidor: { importar tipos(Programa); publico estrutura Projeto: { programa: Programa; }; };",
        ).expect("programa de teste deve ser analisado");
        let tabela = super::simbolos::TabelaSimbolos::construir(&ast);
        let estrutura = tabela.estruturas.get("consumidor.Projeto")
            .expect("estrutura importadora deve existir");
        assert_eq!(
            estrutura.get("programa"),
            Some(&TipoIr::Nomeado("tipos.Programa".to_string()))
        );
    }

    #[test]
    fn aplica_tipos_esperados_a_listas_vazias_e_literais() {
        let programa = compilar(
            "global variavel nomes_globais: lista_texto = []; funcao principal(): { variavel nomes_locais: lista_texto = []; variavel valores: lista_i64 = [1, 2]; variavel total: i64 = 1; total = 2 + 3; };",
        );
        assert!(validar(&programa).is_empty());

        let DeclaracaoIr::VariavelGlobal { tipo, valor, .. } = &programa.declaracoes[0] else {
            panic!("variavel global esperada");
        };
        assert_eq!(tipo, &TipoIr::Lista(Box::new(TipoIr::Texto)));
        assert_eq!(valor.tipo, tipo.clone());

        let instrucoes = &programa.funcoes[0].corpo.instrucoes;
        let InstrucaoIr::DeclaracaoLocal { tipo: tipo_lista, valor: lista, .. } = &instrucoes[0] else {
            panic!("lista local esperada");
        };
        assert_eq!(lista.tipo, tipo_lista.clone());
        let InstrucaoIr::DeclaracaoLocal { tipo: tipo_i64, valor: literal, .. } = &instrucoes[1] else {
            panic!("lista numerica esperada");
        };
        let TipoIr::Lista(elemento) = tipo_i64 else {
            panic!("tipo lista esperado");
        };
        assert_eq!(literal.tipo, TipoIr::Lista(elemento.clone()));
        let InstrucaoIr::DeclaracaoLocal { tipo: tipo_total, valor: inicializador, .. } = &instrucoes[2] else {
            panic!("variavel numerica esperada");
        };
        assert_eq!(inicializador.tipo, tipo_total.clone());
        let InstrucaoIr::Atribuicao { valor: atribuicao, .. } = &instrucoes[3] else {
            panic!("atribuicao esperada");
        };
        assert_eq!(atribuicao.tipo, tipo_total.clone());
    }

    #[test]
    fn aplica_tipo_contextual_a_construtores_de_estrutura_aninhados() {
        let programa = compilar(
            "estrutura Caixa: { itens: lista_i32; }; estrutura Contenedor: { caixa: Caixa; }; funcao principal(): { variavel valor: Contenedor = Contenedor(caixa = Caixa(itens = [])); };",
        );
        let erros = validar(&programa);
        assert!(erros.is_empty(), "{:?}", erros);

        let InstrucaoIr::DeclaracaoLocal { valor, .. } =
            &programa.funcoes[0].corpo.instrucoes[0]
        else {
            panic!("declaracao local esperada");
        };
        let ExpressaoIrTipo::Estrutura { campos, .. } = &valor.valor else {
            panic!("construtor externo esperado");
        };
        let ExpressaoIrTipo::Estrutura { campos: campos_internos, .. } = &campos[0].1.valor else {
            panic!("construtor interno esperado");
        };
        assert_eq!(
            campos_internos[0].1.tipo,
            TipoIr::Lista(Box::new(TipoIr::Inteiro {
                sinalizado: true,
                largura: 32
            }))
        );
    }

    #[test]
    fn baixa_funcao_com_parametros_e_operacoes() {
        let mut programa = compilar(
            "publico funcao somar(a: i32, b: i32) -> i32: { retornar a + b; };",
        );
        assert_eq!(programa.funcoes.len(), 1);
        assert_eq!(programa.funcoes[0].parametros.len(), 2);
        assert!(validar(&programa).is_empty());
        otimizar(&mut programa);
        assert!(validar(&programa).is_empty());
    }

    #[test]
    fn baixa_estruturas_enumeracoes_e_variaveis_globais() {
        let programa = compilar(
            "publico estrutura Pessoa: { idade: i32; }; sinonimo Estado: { Ativo, Inativo, }; variavel total: i32 = 10;",
        );
        assert_eq!(programa.declaracoes.len(), 3);
        assert!(matches!(&programa.declaracoes[0], DeclaracaoIr::Estrutura { .. }));
        assert!(matches!(&programa.declaracoes[1], DeclaracaoIr::Enumeracao { .. }));
    }

    #[test]
    fn baixa_condicionais_lacos_e_controle_de_fluxo() {
        let programa = compilar(
            "funcao executar(valor: booleano): { se (valor): { exibir 1; }; senao: { exibir 2; }; enquanto (valor): { parar; }; };",
        );
        assert_eq!(programa.funcoes.len(), 1);
        assert!(validar(&programa).is_empty());
    }

    #[test]
    fn otimiza_operacoes_constantes_e_remove_codigo_inalcancavel() {
        let mut programa = compilar(
            "funcao calcular() -> i32: { variavel valor: i32 = 2 + 3 * 4; retornar valor; exibir 99; };",
        );
        otimizar(&mut programa);
        let InstrucaoIr::DeclaracaoLocal { valor, .. } = &programa.funcoes[0].corpo.instrucoes[0] else {
            panic!("declaracao local esperada");
        };
        assert_eq!(valor.valor, ExpressaoIrTipo::Constante(ConstanteIr::Inteiro(14)));
        assert_eq!(programa.funcoes[0].corpo.instrucoes.len(), 2);
    }

    #[test]
    fn otimiza_decimais_e_operadores_unarios() {
        let mut programa = compilar(
            "funcao calcular() -> d64: { retornar -(1.5 + 2.5); };",
        );
        otimizar(&mut programa);
        let InstrucaoIr::Retorno(Some(expressao)) = &programa.funcoes[0].corpo.instrucoes[0] else {
            panic!("retorno esperado");
        };
        assert_eq!(
            expressao.valor,
            ExpressaoIrTipo::Constante(ConstanteIr::Decimal(-4.0))
        );
    }

    #[test]
    fn valida_tipos_desconhecidos_e_controle_de_laco_invalido() {
        let expressao = ExpressaoIr {
            tipo: TipoIr::Desconhecido,
            intervalo: Default::default(),
            valor: ExpressaoIrTipo::Variavel("ausente".to_string()),
        };
        let programa = ProgramaIr {
            declaracoes: Vec::new(),
            funcoes: vec![FuncaoIr {
                nome: "invalida".to_string(),
                parametros: Vec::new(),
                retorno: TipoIr::Vazio,
                corpo: BlocoIr { instrucoes: vec![InstrucaoIr::Expressao(expressao), InstrucaoIr::Parar] },
                publica: false,
            }],
        };
        let erros = validar(&programa);
        assert!(erros.iter().any(|e| e.codigo == "IR007"));
        assert!(erros.iter().any(|e| e.codigo == "IR012"));
    }

    #[test]
    fn resolve_chamada_de_funcao_importada() {
        let programa = compilar(
            "modulo Matematica: { publico funcao dobro(valor: i32) -> i32: { retornar valor * 2; }; }; importar Matematica(dobro); funcao principal() -> i32: { retornar dobro(21); };",
        );
        let InstrucaoIr::Retorno(Some(expressao)) =
            &programa.funcoes[1].corpo.instrucoes[0]
        else {
            panic!("retorno esperado");
        };
        assert_eq!(
            expressao.tipo,
            TipoIr::Inteiro {
                sinalizado: true,
                largura: 32
            }
        );
        assert!(matches!(
            &expressao.valor,
            ExpressaoIrTipo::Chamada { nome, .. } if nome == "Matematica.dobro"
        ));
    }

    #[test]
    fn resolve_global_qualificada_dentro_do_modulo() {
        let programa = compilar(
            "modulo Config: { global variavel limite: i32 = 4; publico funcao ler() -> i32: { retornar limite; }; };",
        );
        let InstrucaoIr::Retorno(Some(expressao)) =
            &programa.funcoes[0].corpo.instrucoes[0]
        else {
            panic!("retorno esperado");
        };
        assert_eq!(
            expressao.tipo,
            TipoIr::Inteiro {
                sinalizado: true,
                largura: 32
            }
        );
        assert!(matches!(
            &expressao.valor,
            ExpressaoIrTipo::Variavel(nome) if nome == "Config.limite"
        ));
    }

    #[test]
    fn tabela_de_simbolos_coleta_assinaturas_de_modulos() {
        let ast = parser::analisar(
            "modulo matematica: { publico funcao dobro(valor: i32) -> i32: { retornar valor * 2; }; };",
        ).expect("modulo deve ser analisado");
        let tabela = super::simbolos::TabelaSimbolos::construir(&ast);
        assert!(tabela.funcoes.contains_key("matematica.dobro"));
    }
}
