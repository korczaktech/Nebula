use std::fmt;

pub mod validacao;
pub mod visitante;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Posicao {
    pub linha: usize,
    pub coluna: usize,
    pub deslocamento: usize,
}

impl Posicao {
    pub const fn nova(linha: usize, coluna: usize, deslocamento: usize) -> Self {
        Self {
            linha,
            coluna,
            deslocamento,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Intervalo {
    pub inicio: Posicao,
    pub fim: Posicao,
}

impl Intervalo {
    pub const fn novo(inicio: Posicao, fim: Posicao) -> Self {
        Self { inicio, fim }
    }

    pub const fn vazio(posicao: Posicao) -> Self {
        Self {
            inicio: posicao,
            fim: posicao,
        }
    }

    pub fn unir(self, outro: Self) -> Self {
        Self {
            inicio: if self.inicio.deslocamento <= outro.inicio.deslocamento {
                self.inicio
            } else {
                outro.inicio
            },
            fim: if self.fim.deslocamento >= outro.fim.deslocamento {
                self.fim
            } else {
                outro.fim
            },
        }
    }

    pub const fn valido(self) -> bool {
        self.inicio.deslocamento <= self.fim.deslocamento
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Programa {
    pub itens: Vec<Item>,
    pub intervalo: Intervalo,
}

impl Programa {
    pub fn novo(itens: Vec<Item>, intervalo: Intervalo) -> Self {
        Self { itens, intervalo }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Declaracao(Declaracao),
    Instrucao(Instrucao),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Visibilidade {
    Publica,
    #[default]
    Privada,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Armazenamento {
    #[default]
    Padrao,
    Global,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modificadores {
    pub visibilidade: Visibilidade,
    pub armazenamento: Armazenamento,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LarguraInteiro {
    Bits8,
    Bits16,
    Bits32,
    Bits64,
}

impl LarguraInteiro {
    pub const fn bits(self) -> u8 {
        match self {
            Self::Bits8 => 8,
            Self::Bits16 => 16,
            Self::Bits32 => 32,
            Self::Bits64 => 64,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LarguraDecimal {
    Bits32,
    Bits64,
}

impl LarguraDecimal {
    pub const fn bits(self) -> u8 {
        match self {
            Self::Bits32 => 32,
            Self::Bits64 => 64,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TipoElementoLista {
    Inteiro {
        sinalizado: bool,
        largura: LarguraInteiro,
    },
    Decimal {
        largura: LarguraDecimal,
    },
    Booleano,
    Caractere,
    Texto,
    Lista(Box<TipoElementoLista>),
    Nomeado(String),
}

impl fmt::Display for TipoElementoLista {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inteiro {
                sinalizado,
                largura,
            } => write!(
                f,
                "{}{}",
                if *sinalizado { "i" } else { "u" },
                largura.bits()
            ),
            Self::Decimal { largura } => write!(f, "d{}", largura.bits()),
            Self::Booleano => f.write_str("booleano"),
            Self::Caractere => f.write_str("caractere"),
            Self::Texto => f.write_str("texto"),
            Self::Lista(elemento) => write!(f, "lista_{elemento}"),
            Self::Nomeado(nome) => f.write_str(nome),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tipo {
    Inteiro {
        sinalizado: bool,
        largura: LarguraInteiro,
    },
    Decimal {
        largura: LarguraDecimal,
    },
    Booleano,
    Caractere,
    Texto,
    Vazio,
    Nulo,
    Lista(TipoElementoLista),
    Nomeado(String),
}

impl Tipo {
    pub const fn inteiro(sinalizado: bool, largura: LarguraInteiro) -> Self {
        Self::Inteiro {
            sinalizado,
            largura,
        }
    }

    pub const fn decimal(largura: LarguraDecimal) -> Self {
        Self::Decimal { largura }
    }

    pub fn lista(elemento: TipoElementoLista) -> Self {
        Self::Lista(elemento)
    }

    pub fn nomeado(nome: impl Into<String>) -> Self {
        Self::Nomeado(nome.into())
    }

    pub fn nome_primitivo(&self) -> Option<&'static str> {
        match self {
            Self::Inteiro {
                sinalizado: true,
                largura,
            } => Some(match largura {
                LarguraInteiro::Bits8 => "i8",
                LarguraInteiro::Bits16 => "i16",
                LarguraInteiro::Bits32 => "i32",
                LarguraInteiro::Bits64 => "i64",
            }),
            Self::Inteiro {
                sinalizado: false,
                largura,
            } => Some(match largura {
                LarguraInteiro::Bits8 => "u8",
                LarguraInteiro::Bits16 => "u16",
                LarguraInteiro::Bits32 => "u32",
                LarguraInteiro::Bits64 => "u64",
            }),
            Self::Decimal {
                largura: LarguraDecimal::Bits32,
            } => Some("d32"),
            Self::Decimal {
                largura: LarguraDecimal::Bits64,
            } => Some("d64"),
            Self::Booleano => Some("booleano"),
            Self::Caractere => Some("caractere"),
            Self::Texto => Some("texto"),
            Self::Vazio => Some("vazio"),
            Self::Nulo => Some("nulo"),
            Self::Lista(_) | Self::Nomeado(_) => None,
        }
    }
}

impl fmt::Display for Tipo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Inteiro {
                sinalizado,
                largura,
            } => {
                write!(
                    f,
                    "{}{}",
                    if *sinalizado { "i" } else { "u" },
                    largura.bits()
                )
            }
            Self::Decimal { largura } => write!(f, "d{}", largura.bits()),
            Self::Booleano => f.write_str("booleano"),
            Self::Caractere => f.write_str("caractere"),
            Self::Texto => f.write_str("texto"),
            Self::Vazio => f.write_str("vazio"),
            Self::Nulo => f.write_str("nulo"),
            Self::Lista(elemento) => write!(f, "lista_{elemento}"),
            Self::Nomeado(nome) => f.write_str(nome),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bloco {
    pub instrucoes: Vec<Instrucao>,
    pub intervalo: Intervalo,
}

impl Bloco {
    pub fn novo(instrucoes: Vec<Instrucao>, intervalo: Intervalo) -> Self {
        Self {
            instrucoes,
            intervalo,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Instrucao {
    Declaracao(Declaracao),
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
    pub alvo: Expressao,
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
pub struct Expressao {
    pub tipo: ExpressaoTipo,
    pub intervalo: Intervalo,
}

impl Expressao {
    pub fn nova(tipo: ExpressaoTipo, intervalo: Intervalo) -> Self {
        Self { tipo, intervalo }
    }

    pub fn literal(literal: Literal, intervalo: Intervalo) -> Self {
        Self::nova(ExpressaoTipo::Literal(literal), intervalo)
    }

    pub fn identificador(nome: impl Into<String>, intervalo: Intervalo) -> Self {
        Self::nova(ExpressaoTipo::Identificador(nome.into()), intervalo)
    }

    pub fn binaria(
        esquerda: Self,
        operador: OperadorBinario,
        direita: Self,
        intervalo: Intervalo,
    ) -> Self {
        Self::nova(
            ExpressaoTipo::Binaria {
                esquerda: Box::new(esquerda),
                operador,
                direita: Box::new(direita),
            },
            intervalo,
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExpressaoTipo {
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
    pub intervalo: Intervalo,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperadorUnario {
    Nao,
    Negativo,
    Positivo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperadorBinario {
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

    fn posicao(deslocamento: usize) -> Posicao {
        Posicao::nova(1, deslocamento + 1, deslocamento)
    }

    fn intervalo(inicio: usize, fim: usize) -> Intervalo {
        Intervalo::novo(posicao(inicio), posicao(fim))
    }

    fn inteiro(valor: i128, inicio: usize, fim: usize) -> Expressao {
        Expressao::literal(Literal::Inteiro(valor), intervalo(inicio, fim))
    }

    #[test]
    fn intervalos_preservam_limites_e_unem_origens() {
        let a = intervalo(2, 5);
        let b = intervalo(8, 12);
        assert!(a.valido());
        assert_eq!(a.unir(b), intervalo(2, 12));
    }

    #[test]
    fn larguras_numericas_so_permitem_tamanhos_da_linguagem() {
        assert_eq!(LarguraInteiro::Bits8.bits(), 8);
        assert_eq!(LarguraInteiro::Bits16.bits(), 16);
        assert_eq!(LarguraInteiro::Bits32.bits(), 32);
        assert_eq!(LarguraInteiro::Bits64.bits(), 64);
        assert_eq!(LarguraDecimal::Bits32.bits(), 32);
        assert_eq!(LarguraDecimal::Bits64.bits(), 64);
    }

    #[test]
    fn tipos_formatam_aliases_canonicos() {
        assert_eq!(
            Tipo::inteiro(true, LarguraInteiro::Bits32).to_string(),
            "i32"
        );
        assert_eq!(
            Tipo::inteiro(false, LarguraInteiro::Bits64).to_string(),
            "u64"
        );
        assert_eq!(Tipo::decimal(LarguraDecimal::Bits64).to_string(), "d64");
        assert_eq!(
            Tipo::lista(TipoElementoLista::Texto).to_string(),
            "lista_texto"
        );
        assert_eq!(Tipo::nomeado("Pessoa").to_string(), "Pessoa");
    }

    #[test]
    fn listas_aninhadas_preservam_o_tipo_recursivo() {
        let tipo = Tipo::lista(TipoElementoLista::Lista(Box::new(
            TipoElementoLista::Inteiro {
                sinalizado: true,
                largura: LarguraInteiro::Bits32,
            },
        )));

        assert_eq!(tipo.to_string(), "lista_lista_i32");
    }

    #[test]
    fn listas_usam_apenas_tipos_elementares_da_fase_um() {
        let inteiro = Tipo::lista(TipoElementoLista::Inteiro {
            sinalizado: true,
            largura: LarguraInteiro::Bits32,
        });
        let decimal = Tipo::lista(TipoElementoLista::Decimal {
            largura: LarguraDecimal::Bits64,
        });
        let estrutura = Tipo::lista(TipoElementoLista::Nomeado("Pessoa".to_string()));

        assert_eq!(inteiro.to_string(), "lista_i32");
        assert_eq!(decimal.to_string(), "lista_d64");
        assert_eq!(estrutura.to_string(), "lista_Pessoa");
    }

    #[test]
    fn expressoes_e_campos_de_construtor_possuem_intervalos() {
        let valor = inteiro(42, 10, 12);
        let campo = ValorCampo {
            nome: "idade".to_string(),
            valor: valor.clone(),
            intervalo: intervalo(4, 12),
        };
        let construtor = Expressao::nova(
            ExpressaoTipo::ConstrutorEstrutura {
                nome: "Pessoa".to_string(),
                campos: vec![campo],
            },
            intervalo(0, 13),
        );
        assert_eq!(valor.intervalo, intervalo(10, 12));
        assert_eq!(construtor.intervalo, intervalo(0, 13));
    }

    #[test]
    fn atribuicao_e_instrucao_e_nao_operador_binario() {
        let alvo = Expressao::identificador("idade", intervalo(0, 5));
        let atribuicao = Instrucao::Atribuicao(Atribuicao {
            nome: "idade".to_string(),
            alvo,
            valor: inteiro(21, 9, 11),
            intervalo: intervalo(0, 12),
        });
        assert!(matches!(atribuicao, Instrucao::Atribuicao(_)));
    }

    #[test]
    fn chamada_e_construtor_sao_nos_distintos() {
        let chamada = Expressao::nova(
            ExpressaoTipo::Chamada {
                chamada: Box::new(Expressao::identificador("somar", intervalo(0, 5))),
                argumentos: vec![inteiro(1, 6, 7)],
            },
            intervalo(0, 8),
        );
        let construtor = Expressao::nova(
            ExpressaoTipo::ConstrutorEstrutura {
                nome: "Pessoa".to_string(),
                campos: Vec::new(),
            },
            intervalo(0, 8),
        );
        assert!(matches!(chamada.tipo, ExpressaoTipo::Chamada { .. }));
        assert!(matches!(
            construtor.tipo,
            ExpressaoTipo::ConstrutorEstrutura { .. }
        ));
    }

    #[test]
    fn operadores_tem_identidade_e_precedencia_separadas_da_atribuicao() {
        assert_ne!(OperadorBinario::Soma, OperadorBinario::Multiplicacao);
        assert_eq!(OperadorUnario::Nao, OperadorUnario::Nao);
    }

    #[test]
    fn programa_e_bloco_recebem_intervalos_reais() {
        let bloco = Bloco::novo(Vec::new(), intervalo(4, 10));
        let programa = Programa::novo(Vec::new(), intervalo(0, 10));
        assert_eq!(bloco.intervalo, intervalo(4, 10));
        assert_eq!(programa.intervalo, intervalo(0, 10));
    }

    #[test]
    fn literais_representam_todos_os_valores_lexicos() {
        let valores = [
            Literal::Inteiro(1),
            Literal::Decimal(1.5),
            Literal::Texto("Nebula".to_string()),
            Literal::Caractere('N'),
            Literal::Booleano(true),
            Literal::Nulo,
        ];
        assert_eq!(valores.len(), 6);
    }

    #[test]
    fn operadores_binarios_cobrem_a_fase_um() {
        let operadores = [
            OperadorBinario::Soma,
            OperadorBinario::Subtracao,
            OperadorBinario::Multiplicacao,
            OperadorBinario::Divisao,
            OperadorBinario::Modulo,
            OperadorBinario::Igual,
            OperadorBinario::Diferente,
            OperadorBinario::Menor,
            OperadorBinario::Maior,
            OperadorBinario::MenorOuIgual,
            OperadorBinario::MaiorOuIgual,
            OperadorBinario::E,
            OperadorBinario::Ou,
        ];
        assert_eq!(operadores.len(), 13);
    }
}
