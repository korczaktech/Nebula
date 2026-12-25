use crate::ast::{Intervalo, Posicao};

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
    pub intervalo: Intervalo,
    pub literal: Option<ValorLiteral>,
}

impl Token {
    pub fn novo(tipo: TipoToken, valor: impl Into<String>, linha: usize, coluna: usize) -> Self {
        Self::novo_com_intervalo(
            tipo,
            valor,
            Intervalo::vazio(Posicao::nova(linha, coluna, 0)),
        )
    }

    pub fn novo_com_intervalo(
        tipo: TipoToken,
        valor: impl Into<String>,
        intervalo: Intervalo,
    ) -> Self {
        Self {
            tipo,
            valor: valor.into(),
            linha: intervalo.inicio.linha,
            coluna: intervalo.inicio.coluna,
            intervalo,
            literal: None,
        }
    }

    pub fn com_intervalo(mut self, intervalo: Intervalo) -> Self {
        self.linha = intervalo.inicio.linha;
        self.coluna = intervalo.inicio.coluna;
        self.intervalo = intervalo;
        self
    }

    pub fn com_literal(mut self, literal: ValorLiteral) -> Self {
        self.literal = Some(literal);
        self
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn token_preserva_intervalo_com_deslocamento_em_bytes() {
        let intervalo = Intervalo::novo(
            Posicao::nova(2, 3, 5),
            Posicao::nova(2, 6, 9),
        );
        let token = Token::novo_com_intervalo(
            TipoToken::Identificador,
            "nome",
            intervalo,
        );
        assert_eq!(token.linha, 2);
        assert_eq!(token.coluna, 3);
        assert_eq!(token.intervalo, intervalo);
    }

    #[test]
    fn token_vazio_tem_intervalo_de_tamanho_zero() {
        let token = Token::novo(TipoToken::FimArquivo, "", 1, 1);
        assert_eq!(token.intervalo.inicio.deslocamento, 0);
        assert_eq!(token.intervalo.fim.deslocamento, 0);
    }
}
