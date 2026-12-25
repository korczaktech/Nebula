use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Posicao {
    pub linha: usize,
    pub coluna: usize,
    pub deslocamento: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Intervalo {
    pub inicio: Posicao,
    pub fim: Posicao,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Programa {
    pub itens: Vec<Item>,
    pub intervalo: Intervalo,
}

impl Programa {
    pub fn novo(itens: Vec<Item>) -> Self {
        Self {
            itens,
            intervalo: Intervalo::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Declaracao(Declaracao),
    Instrucao(Instrucao),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibilidade {
    Publica,
    Privada,
}

impl Default for Visibilidade {
    fn default() -> Self {
        Self::Privada
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Armazenamento {
    Padrao,
    Global,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Modificadores {
    pub visibilidade: Visibilidade,
    pub armazenamento: Armazenamento,
}

impl Default for Modificadores {
    fn default() -> Self {
        Self {
            visibilidade: Visibilidade::Privada,
            armazenamento: Armazenamento::Padrao,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Declaracao {
    Importacao(Importacao),
    Modulo(Modulo),
    Variavel(Variavel),
    Constante(Constante),
    Estrutura(Estrutura),
    Enumeracao(Enumeracao),
    Funcao(Funcao),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Importacao {
    pub biblioteca: String,
    pub recurso: String,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Modulo {
    pub nome: String,
    pub modificadores: Modificadores,
    pub itens: Vec<Item>,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Variavel {
    pub nome: String,
    pub tipo: Tipo,
    pub inicializador: Expressao,
    pub modificadores: Modificadores,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Constante {
    pub nome: String,
    pub tipo: Tipo,
    pub valor: Expressao,
    pub modificadores: Modificadores,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Estrutura {
    pub nome: String,
    pub campos: Vec<Campo>,
    pub modificadores: Modificadores,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Campo {
    pub nome: String,
    pub tipo: Tipo,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Enumeracao {
    pub nome: String,
    pub variantes: Vec<VarianteEnumeracao>,
    pub modificadores: Modificadores,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VarianteEnumeracao {
    pub nome: String,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Funcao {
    pub nome: String,
    pub parametros: Vec<Parametro>,
    pub retorno: Option<Tipo>,
    pub corpo: Bloco,
    pub modificadores: Modificadores,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parametro {
    pub nome: String,
    pub tipo: Tipo,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Tipo {
    Inteiro {
        sinalizado: bool,
        bits: u8,
    },
    Decimal {
        bits: u8,
    },
    Booleano,
    Caractere,
    Texto,
    Vazio,
    Nulo,
    Lista(Box<Tipo>),
    Nomeado(String),
}

impl Tipo {
    pub fn inteiro(sinalizado: bool, bits: u8) -> Self {
        Self::Inteiro { sinalizado, bits }
    }

    pub fn decimal(bits: u8) -> Self {
        Self::Decimal { bits }
    }

    pub fn lista(elemento: Tipo) -> Self {
        Self::Lista(Box::new(elemento))
    }

    pub fn nomeado(nome: impl Into<String>) -> Self {
        Self::Nomeado(nome.into())
    }
}

impl fmt::Display for Tipo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inteiro { sinalizado: true, bits } => write!(f, "i{bits}"),
            Self::Inteiro { sinalizado: false, bits } => write!(f, "u{bits}"),
            Self::Decimal { bits } => write!(f, "d{bits}"),
            Self::Booleano => write!(f, "booleano"),
            Self::Caractere => write!(f, "caractere"),
            Self::Texto => write!(f, "texto"),
            Self::Vazio => write!(f, "vazio"),
            Self::Nulo => write!(f, "nulo"),
            Self::Lista(elemento) => write!(f, "lista_{elemento}"),
            Self::Nomeado(nome) => write!(f, "{nome}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bloco {
    pub instrucoes: Vec<Instrucao>,
    pub intervalo: Intervalo,
}

impl Bloco {
    pub fn novo(instrucoes: Vec<Instrucao>) -> Self {
        Self {
            instrucoes,
            intervalo: Intervalo::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Instrucao {
    Declaracao(Box<Declaracao>),
    Atribuicao(Atribuicao),
    Retorno(Retorno),
    Exibicao(Exibicao),
    EscritaArquivo(EscritaArquivo),
    Condicional(Condicional),
    Enquanto(Enquanto),
    Para(Para),
    Combinar(Combinar),
    Parar(Intervalo),
    Continuar(Intervalo),
    Bloco(Bloco),
    Expressao(Expressao),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Atribuicao {
    pub nome: String,
    pub valor: Expressao,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Retorno {
    pub valor: Option<Expressao>,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Exibicao {
    pub valor: Expressao,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EscritaArquivo {
    pub caminho: Expressao,
    pub conteudo: Expressao,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Condicional {
    pub condicao: Expressao,
    pub corpo: Bloco,
    pub alternativa: Option<Bloco>,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Enquanto {
    pub condicao: Expressao,
    pub corpo: Bloco,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Para {
    pub variavel: String,
    pub iteravel: Expressao,
    pub corpo: Bloco,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Combinar {
    pub valor: Expressao,
    pub casos: Vec<Caso>,
    pub padrao: Option<Bloco>,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Caso {
    pub valor: Expressao,
    pub corpo: Bloco,
    pub intervalo: Intervalo,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expressao {
    Literal(Literal),
    Identificador(String),
    Unaria {
        operador: OperadorUnario,
        operando: Box<Expressao>,
    },
    Binaria {
        esquerda: Box<Expressao>,
        operador: OperadorBinario,
        direita: Box<Expressao>,
    },
    Chamada {
        chamada: Box<Expressao>,
        argumentos: Vec<Expressao>,
    },
    AcessoMembro {
        objeto: Box<Expressao>,
        membro: String,
    },
    AcessoIndice {
        objeto: Box<Expressao>,
        indice: Box<Expressao>,
    },
    Lista(Vec<Expressao>),
    ConstrutorEstrutura {
        nome: String,
        campos: Vec<ValorCampo>,
    },
    LeituraArquivo {
        caminho: Box<Expressao>,
    },
    ArgumentosCli,
    Agrupada(Box<Expressao>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValorCampo {
    pub nome: String,
    pub valor: Expressao,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Inteiro(i128),
    Decimal(f64),
    Texto(String),
    Caractere(char),
    Booleano(bool),
    Nulo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperadorUnario {
    Nao,
    Negativo,
    Positivo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperadorBinario {
    Atribuicao,
    Soma,
    Subtracao,
    Multiplicacao,
    Divisao,
    Modulo,
    Igual,
    Diferente,
    Menor,
    Maior,
    MenorOuIgual,
    MaiorOuIgual,
    E,
    Ou,
}

#[cfg(test)]
mod testes {
    use super::*;

    fn identificador(nome: &str) -> Expressao {
        Expressao::Identificador(nome.to_string())
    }

    fn inteiro(valor: i128) -> Expressao {
        Expressao::Literal(Literal::Inteiro(valor))
    }

    #[test]
    fn cria_programa_vazio() {
        let programa = Programa::novo(Vec::new());
        assert!(programa.itens.is_empty());
    }

    #[test]
    fn visibilidade_padrao_e_privada() {
        assert_eq!(Visibilidade::default(), Visibilidade::Privada);
    }

    #[test]
    fn modificadores_padrao_sao_privados_e_locais() {
        assert_eq!(
            Modificadores::default(),
            Modificadores {
                visibilidade: Visibilidade::Privada,
                armazenamento: Armazenamento::Padrao,
            }
        );
    }

    #[test]
    fn representa_tipos_inteiros_com_sinal_e_sem_sinal() {
        assert_eq!(Tipo::inteiro(true, 32).to_string(), "i32");
        assert_eq!(Tipo::inteiro(false, 64).to_string(), "u64");
    }

    #[test]
    fn representa_tipos_decimais() {
        assert_eq!(Tipo::decimal(32).to_string(), "d32");
        assert_eq!(Tipo::decimal(64).to_string(), "d64");
    }

    #[test]
    fn representa_lista_e_tipo_nomeado() {
        assert_eq!(Tipo::lista(Tipo::Texto).to_string(), "lista_texto");
        assert_eq!(Tipo::nomeado("Pessoa").to_string(), "Pessoa");
    }

    #[test]
    fn representa_declaracao_de_variavel() {
        let variavel = Variavel {
            nome: "idade".to_string(),
            tipo: Tipo::inteiro(true, 32),
            inicializador: inteiro(20),
            modificadores: Modificadores::default(),
            intervalo: Intervalo::default(),
        };

        assert_eq!(variavel.nome, "idade");
        assert_eq!(variavel.tipo, Tipo::inteiro(true, 32));
    }

    #[test]
    fn representa_funcao_com_parametros_e_retorno() {
        let funcao = Funcao {
            nome: "somar".to_string(),
            parametros: vec![
                Parametro {
                    nome: "a".to_string(),
                    tipo: Tipo::inteiro(true, 32),
                    intervalo: Intervalo::default(),
                },
                Parametro {
                    nome: "b".to_string(),
                    tipo: Tipo::inteiro(true, 32),
                    intervalo: Intervalo::default(),
                },
            ],
            retorno: Some(Tipo::inteiro(true, 32)),
            corpo: Bloco::novo(vec![Instrucao::Retorno(Retorno {
                valor: Some(Expressao::Binaria {
                    esquerda: Box::new(identificador("a")),
                    operador: OperadorBinario::Soma,
                    direita: Box::new(identificador("b")),
                }),
                intervalo: Intervalo::default(),
            })]),
            modificadores: Modificadores::default(),
            intervalo: Intervalo::default(),
        };

        assert_eq!(funcao.parametros.len(), 2);
        assert_eq!(funcao.retorno, Some(Tipo::inteiro(true, 32)));
    }

    #[test]
    fn representa_estrutura_e_enumeracao() {
        let estrutura = Estrutura {
            nome: "Pessoa".to_string(),
            campos: vec![Campo {
                nome: "nome".to_string(),
                tipo: Tipo::Texto,
                intervalo: Intervalo::default(),
            }],
            modificadores: Modificadores::default(),
            intervalo: Intervalo::default(),
        };
        let enumeracao = Enumeracao {
            nome: "Estado".to_string(),
            variantes: vec![VarianteEnumeracao {
                nome: "Ativo".to_string(),
                intervalo: Intervalo::default(),
            }],
            modificadores: Modificadores::default(),
            intervalo: Intervalo::default(),
        };

        assert_eq!(estrutura.campos.len(), 1);
        assert_eq!(enumeracao.variantes[0].nome, "Ativo");
    }

    #[test]
    fn representa_condicional_com_alternativa() {
        let condicional = Condicional {
            condicao: Expressao::Binaria {
                esquerda: Box::new(identificador("idade")),
                operador: OperadorBinario::MaiorOuIgual,
                direita: Box::new(inteiro(18)),
            },
            corpo: Bloco::novo(Vec::new()),
            alternativa: Some(Bloco::novo(Vec::new())),
            intervalo: Intervalo::default(),
        };

        assert!(condicional.alternativa.is_some());
    }

    #[test]
    fn representa_lacos_e_controle_de_fluxo() {
        let enquanto = Enquanto {
            condicao: Expressao::Literal(Literal::Booleano(true)),
            corpo: Bloco::novo(vec![Instrucao::Parar(Intervalo::default())]),
            intervalo: Intervalo::default(),
        };
        let para = Para {
            variavel: "numero".to_string(),
            iteravel: identificador("numeros"),
            corpo: Bloco::novo(vec![Instrucao::Continuar(Intervalo::default())]),
            intervalo: Intervalo::default(),
        };

        assert_eq!(enquanto.corpo.instrucoes.len(), 1);
        assert_eq!(para.variavel, "numero");
    }

    #[test]
    fn representa_combinacao_de_casos() {
        let combinar = Combinar {
            valor: identificador("estado"),
            casos: vec![Caso {
                valor: Expressao::AcessoMembro {
                    objeto: Box::new(identificador("Estado")),
                    membro: "Ativo".to_string(),
                },
                corpo: Bloco::novo(Vec::new()),
                intervalo: Intervalo::default(),
            }],
            padrao: Some(Bloco::novo(Vec::new())),
            intervalo: Intervalo::default(),
        };

        assert_eq!(combinar.casos.len(), 1);
        assert!(combinar.padrao.is_some());
    }

    #[test]
    fn representa_chamadas_indices_e_listas() {
        let chamada = Expressao::Chamada {
            chamada: Box::new(identificador("somar")),
            argumentos: vec![inteiro(10), inteiro(20)],
        };
        let indice = Expressao::AcessoIndice {
            objeto: Box::new(identificador("numeros")),
            indice: Box::new(inteiro(0)),
        };
        let lista = Expressao::Lista(vec![inteiro(10), inteiro(20)]);

        assert!(matches!(chamada, Expressao::Chamada { .. }));
        assert!(matches!(indice, Expressao::AcessoIndice { .. }));
        assert!(matches!(lista, Expressao::Lista(_)));
    }

    #[test]
    fn representa_construtor_de_estrutura() {
        let construtor = Expressao::ConstrutorEstrutura {
            nome: "Pessoa".to_string(),
            campos: vec![ValorCampo {
                nome: "nome".to_string(),
                valor: Expressao::Literal(Literal::Texto("Ana".to_string())),
            }],
        };

        assert!(matches!(
            construtor,
            Expressao::ConstrutorEstrutura { .. }
        ));
    }

    #[test]
    fn representa_operadores_unarios_e_binarios() {
        let expressao = Expressao::Unaria {
            operador: OperadorUnario::Nao,
            operando: Box::new(Expressao::Binaria {
                esquerda: Box::new(identificador("ativo")),
                operador: OperadorBinario::E,
                direita: Box::new(identificador("administrador")),
            }),
        };

        assert!(matches!(expressao, Expressao::Unaria { .. }));
        assert_eq!(OperadorBinario::Modulo, OperadorBinario::Modulo);
    }

    #[test]
    fn representa_leitura_escrita_e_argumentos_cli() {
        let leitura = Expressao::LeituraArquivo {
            caminho: Box::new(Expressao::Literal(Literal::Texto(
                "dados.txt".to_string(),
            ))),
        };
        let escrita = Instrucao::EscritaArquivo(EscritaArquivo {
            caminho: Expressao::Literal(Literal::Texto("dados.txt".to_string())),
            conteudo: Expressao::Literal(Literal::Texto("conteudo".to_string())),
            intervalo: Intervalo::default(),
        });

        assert!(matches!(leitura, Expressao::LeituraArquivo { .. }));
        assert!(matches!(escrita, Instrucao::EscritaArquivo(_)));
        assert!(matches!(Expressao::ArgumentosCli, Expressao::ArgumentosCli));
    }

    #[test]
    fn representa_importacao_e_modulo() {
        let importacao = Importacao {
            biblioteca: "sistema".to_string(),
            recurso: "iniciar".to_string(),
            intervalo: Intervalo::default(),
        };
        let modulo = Modulo {
            nome: "sistema".to_string(),
            modificadores: Modificadores::default(),
            itens: vec![Item::Declaracao(Declaracao::Importacao(importacao))],
            intervalo: Intervalo::default(),
        };

        assert_eq!(modulo.nome, "sistema");
        assert_eq!(modulo.itens.len(), 1);
    }
}
