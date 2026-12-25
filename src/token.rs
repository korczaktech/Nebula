#[derive(Clone, Debug, PartialEq)]
pub enum TipoToken {
    Identificador,
    Inteiro,
    Decimal,
    Texto,
    Caractere,
    PalavraReservada,
    Operador,
    Delimitador,
    Pontuacao,
    FimArquivo,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ValorLiteral {
    Inteiro(i128),
    Decimal(f64),
    Texto(String),
    Booleano(bool),
    Caractere(char),
    Nulo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub tipo: TipoToken,
    pub valor: String,
    pub linha: usize,
    pub coluna: usize,
    pub literal: Option<ValorLiteral>,
}

impl Token {
    pub fn novo(
        tipo: TipoToken,
        valor: impl Into<String>,
        linha: usize,
        coluna: usize,
    ) -> Self {
        Self {
            tipo,
            valor: valor.into(),
            linha,
            coluna,
            literal: None,
        }
    }

    pub fn com_literal(mut self, literal: ValorLiteral) -> Self {
        self.literal = Some(literal);
        self
    }
}
