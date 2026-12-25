#[derive(Clone, Debug, PartialEq)]
pub enum TipoToken {
    Identificador,
    Numero,
    Delimitador,
    Texto,
    Operador,
    PalavraReservada,
    Atribuicao,
    Comparacao,
    Logico,
    Incremento,
    Pontuacao,
    FimArquivo,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ValorLiteral {
    Inteiro(i64),
    Decimal(f64),
    Texto(String),
    Booleano(bool),
    Caractere(char),
}

#[derive(Clone, Debug)]
pub struct Token {
    tipo: TipoToken,
    valor: String,
    linha: usize,
    coluna: usize,
    literal: Option<ValorLiteral>,
}
