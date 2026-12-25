#[Derive(Clone, Debug, PartialEq)]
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
#[Derive(Clone, Debug, PartialEq)]
pub enum Valorliteral {
    Inteiro(i64),
    Decimal(f64),
    Texto(String),
    Booleano(bool),
    Caractere(char)
}
#[Derive(Clone, Debug)]
pub struct Token {
    tipo: TipoToken,
    valor: String,
    linha: usize,
    coluna: usize,
    literal: Option<ValorLiteral>,
}