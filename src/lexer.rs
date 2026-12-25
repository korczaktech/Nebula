use crate::ast::{Intervalo, Posicao};
use crate::token::{TipoToken, Token, ValorLiteral};
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub struct ErroLexico {
    pub mensagem: String,
    pub linha: usize,
    pub coluna: usize,
}

impl fmt::Display for ErroLexico {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} na linha {}, coluna {}",
            self.mensagem, self.linha, self.coluna
        )
    }
}

impl std::error::Error for ErroLexico {}

pub struct Lexer {
    caracteres: Vec<char>,
    posicao: usize,
    linha: usize,
    coluna: usize,
    deslocamento_bytes: usize,
    tokens: Vec<Token>,
}

impl Lexer {
    pub fn novo(codigo: &str) -> Self {
        Self {
            caracteres: codigo.chars().collect(),
            posicao: 0,
            linha: 1,
            coluna: 1,
            deslocamento_bytes: 0,
            tokens: Vec::new(),
        }
    }

    pub fn tokenizar(mut self) -> Result<Vec<Token>, ErroLexico> {
        while let Some(caractere) = self.atual() {
            if caractere.is_whitespace() {
                self.avancar();
                continue;
            }

            if caractere == '/' && self.proximo() == Some('/') {
                self.comentario_linha();
                continue;
            }

            if caractere == '/' && self.proximo() == Some('*') {
                self.comentario_bloco()?;
                continue;
            }

            if caractere.is_alphabetic() || caractere == '_' {
                self.identificador();
                continue;
            }

            if caractere.is_ascii_digit() {
                self.numero()?;
                continue;
            }

            match caractere {
                '"' => self.texto()?,
                '\'' => self.caractere()?,
                '=' | '!' | '<' | '>' | '+' | '-' | '*' | '/' | '%' => {
                    self.operador_ou_seta();
                }
                '(' | ')' | '[' | ']' | '{' | '}' => self.delimitador(),
                ';' | ':' | ',' | '.' => self.pontuacao(),
                _ => {
                    return Err(self.erro(format!("Caractere inesperado: {caractere}")));
                }
            }
        }

        let posicao_final = Posicao::nova(
            self.linha,
            self.coluna,
            self.deslocamento_bytes,
        );
        self.tokens.push(Token::novo_com_intervalo(
            TipoToken::FimArquivo,
            "",
            Intervalo::vazio(posicao_final),
        ));

        Ok(self.tokens)
    }

    fn atual(&self) -> Option<char> {
        self.caracteres.get(self.posicao).copied()
    }

    fn proximo(&self) -> Option<char> {
        self.caracteres.get(self.posicao + 1).copied()
    }

    fn avancar(&mut self) -> Option<char> {
        let caractere = self.atual()?;
        self.posicao += 1;
        self.deslocamento_bytes += caractere.len_utf8();

        if caractere == '\n' {
            self.linha += 1;
            self.coluna = 1;
        } else {
            self.coluna += 1;
        }

        Some(caractere)
    }

    fn erro(&self, mensagem: impl Into<String>) -> ErroLexico {
        ErroLexico {
            mensagem: mensagem.into(),
            linha: self.linha,
            coluna: self.coluna,
        }
    }

    fn adicionar(
        &mut self,
        tipo: TipoToken,
        valor: String,
        linha: usize,
        coluna: usize,
        deslocamento_inicio: usize,
        literal: Option<ValorLiteral>,
    ) {
        let intervalo = Intervalo::novo(
            Posicao::nova(linha, coluna, deslocamento_inicio),
            Posicao::nova(self.linha, self.coluna, self.deslocamento_bytes),
        );
        let mut token = Token::novo_com_intervalo(tipo, valor, intervalo);
        token.literal = literal;
        self.tokens.push(token);
    }

    fn comentario_linha(&mut self) {
        while let Some(caractere) = self.atual() {
            if caractere == '\n' {
                break;
            }
            self.avancar();
        }
    }

    fn comentario_bloco(&mut self) -> Result<(), ErroLexico> {
        let linha_inicio = self.linha;
        let coluna_inicio = self.coluna;
        self.avancar();
        self.avancar();

        while let Some(caractere) = self.atual() {
            if caractere == '*' && self.proximo() == Some('/') {
                self.avancar();
                self.avancar();
                return Ok(());
            }
            self.avancar();
        }

        Err(ErroLexico {
            mensagem: "Comentario de bloco nao foi fechado".to_string(),
            linha: linha_inicio,
            coluna: coluna_inicio,
        })
    }

    fn identificador(&mut self) {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        let inicio = self.posicao;

        while let Some(caractere) = self.atual() {
            if caractere.is_alphanumeric() || caractere == '_' {
                self.avancar();
            } else {
                break;
            }
        }

        let valor: String = self.caracteres[inicio..self.posicao].iter().collect();
        let tipo = if Self::eh_palavra_reservada(&valor) {
            TipoToken::PalavraReservada
        } else {
            TipoToken::Identificador
        };

        let literal = match valor.as_str() {
            "verdadeiro" => Some(ValorLiteral::Booleano(true)),
            "falso" => Some(ValorLiteral::Booleano(false)),
            "nulo" => Some(ValorLiteral::Nulo),
            _ => None,
        };

        self.adicionar(tipo, valor, linha, coluna, deslocamento_inicio, literal);
    }

    fn eh_palavra_reservada(valor: &str) -> bool {
        matches!(
            valor,
            "variavel"
                | "var"
                | "constante"
                | "const"
                | "global"
                | "publico"
                | "pub"
                | "privado"
                | "priv"
                | "modulo"
                | "importar"
                | "estrutura"
                | "sinonimo"
                | "sin"
                | "funcao"
                | "retornar"
                | "retorne"
                | "volte"
                | "voltar"
                | "se"
                | "senao"
                | "enquanto"
                | "para"
                | "em"
                | "parar"
                | "pare"
                | "continuar"
                | "continue"
                | "continua"
                | "prossiga"
                | "combinar"
                | "caso"
                | "padrao"
                | "verdadeiro"
                | "falso"
                | "nulo"
                | "e"
                | "ou"
                | "nao"
                | "exibir"
                | "mostrar"
                | "escrever"
                | "emitir"
                | "saida"
                | "leitura"
                | "escrita"
                | "argumentos_cli"
                | "lista"
                | "texto"
                | "caractere"
                | "car"
                | "booleano"
                | "vazio"
                | "i8"
                | "i16"
                | "i32"
                | "i64"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "d32"
                | "d64"
                | "inteiro_i8"
                | "inteiro_i16"
                | "inteiro_i32"
                | "inteiro_i64"
                | "inteiro_u8"
                | "inteiro_u16"
                | "inteiro_u32"
                | "inteiro_u64"
        )
    }

    fn numero(&mut self) -> Result<(), ErroLexico> {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        let inicio = self.posicao;

        while matches!(self.atual(), Some(c) if c.is_ascii_digit() || c == '_') {
            self.avancar();
        }

        let mut decimal = false;
        if self.atual() == Some('.') && matches!(self.proximo(), Some(c) if c.is_ascii_digit()) {
            decimal = true;
            self.avancar();
            while matches!(self.atual(), Some(c) if c.is_ascii_digit() || c == '_') {
                self.avancar();
            }
        }

        let valor: String = self.caracteres[inicio..self.posicao].iter().collect();
        let normalizado = valor.replace('_', "");

        if decimal {
            let numero = normalizado.parse::<f64>().map_err(|_| ErroLexico {
                mensagem: format!("Literal decimal invalido: {valor}"),
                linha,
                coluna,
            })?;
            self.adicionar(
                TipoToken::Decimal,
                valor,
                linha,
                coluna,
                deslocamento_inicio,
                Some(ValorLiteral::Decimal(numero)),
            );
        } else {
            let numero = normalizado.parse::<i128>().map_err(|_| ErroLexico {
                mensagem: format!("Literal inteiro fora do intervalo suportado: {valor}"),
                linha,
                coluna,
            })?;
            self.adicionar(
                TipoToken::Inteiro,
                valor,
                linha,
                coluna,
                deslocamento_inicio,
                Some(ValorLiteral::Inteiro(numero)),
            );
        }

        Ok(())
    }

    fn texto(&mut self) -> Result<(), ErroLexico> {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        self.avancar();
        let mut valor = String::new();

        while let Some(caractere) = self.atual() {
            match caractere {
                '"' => {
                    self.avancar();
                    self.adicionar(
                        TipoToken::Texto,
                        valor.clone(),
                        linha,
                        coluna,
                        deslocamento_inicio,
                        Some(ValorLiteral::Texto(valor)),
                    );
                    return Ok(());
                }
                '\\' => {
                    self.avancar();
                    valor.push(self.ler_escape(linha, coluna)?);
                }
                '\n' => {
                    return Err(ErroLexico {
                        mensagem: "Texto nao pode atravessar uma linha sem escape".to_string(),
                        linha,
                        coluna,
                    });
                }
                _ => {
                    valor.push(caractere);
                    self.avancar();
                }
            }
        }

        Err(ErroLexico {
            mensagem: "Texto sem aspas de fechamento".to_string(),
            linha,
            coluna,
        })
    }

    fn caractere(&mut self) -> Result<(), ErroLexico> {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        self.avancar();

        let valor = match self.atual() {
            Some('\\') => {
                self.avancar();
                self.ler_escape(linha, coluna)?
            }
            Some('\'') | Some('\n') | None => {
                return Err(ErroLexico {
                    mensagem: "Literal de caractere invalido".to_string(),
                    linha,
                    coluna,
                });
            }
            Some(caractere) => {
                self.avancar();
                caractere
            }
        };

        if self.atual() != Some('\'') {
            return Err(ErroLexico {
                mensagem: "Literal de caractere deve conter exatamente um caractere".to_string(),
                linha,
                coluna,
            });
        }

        self.avancar();
        self.adicionar(
            TipoToken::Caractere,
            valor.to_string(),
            linha,
            coluna,
            deslocamento_inicio,
            Some(ValorLiteral::Caractere(valor)),
        );
        Ok(())
    }

    fn ler_escape(&mut self, linha: usize, coluna: usize) -> Result<char, ErroLexico> {
        match self.avancar() {
            Some('n') => Ok('\n'),
            Some('r') => Ok('\r'),
            Some('t') => Ok('\t'),
            Some('"') => Ok('"'),
            Some('\'') => Ok('\''),
            Some('\\') => Ok('\\'),
            Some(_) => Err(ErroLexico {
                mensagem: "Sequencia de escape nao reconhecida".to_string(),
                linha,
                coluna,
            }),
            None => Err(ErroLexico {
                mensagem: "Escape incompleto".to_string(),
                linha,
                coluna,
            }),
        }
    }

    fn operador_ou_seta(&mut self) {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        let primeiro = self.avancar().unwrap();

        let valor = if matches!(
            (primeiro, self.atual()),
            ('=', Some('='))
                | ('!', Some('='))
                | ('<', Some('='))
                | ('>', Some('='))
                | ('-', Some('>'))
        ) {
            let segundo = self.avancar().unwrap();
            format!("{primeiro}{segundo}")
        } else {
            primeiro.to_string()
        };

        let tipo = if valor == "->" {
            TipoToken::Pontuacao
        } else {
            TipoToken::Operador
        };

        self.adicionar(tipo, valor, linha, coluna, deslocamento_inicio, None);
    }

    fn delimitador(&mut self) {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        let valor = self.avancar().unwrap().to_string();
        self.adicionar(
            TipoToken::Delimitador,
            valor,
            linha,
            coluna,
            deslocamento_inicio,
            None,
        );
    }

    fn pontuacao(&mut self) {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        let valor = self.avancar().unwrap().to_string();
        self.adicionar(
            TipoToken::Pontuacao,
            valor,
            linha,
            coluna,
            deslocamento_inicio,
            None,
        );
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn registra_intervalos_em_bytes_utf8() {
        let tokens = Lexer::novo("á x").tokenizar().unwrap();

        assert_eq!(tokens[0].intervalo.inicio.deslocamento, 0);
        assert_eq!(tokens[0].intervalo.fim.deslocamento, 2);
        assert_eq!(tokens[1].intervalo.inicio.deslocamento, 3);
        assert_eq!(tokens[1].intervalo.fim.deslocamento, 4);
        assert_eq!(tokens[2].intervalo.inicio.deslocamento, 4);
        assert_eq!(tokens[2].intervalo.fim.deslocamento, 4);
        assert_eq!(tokens[1].linha, 1);
        assert_eq!(tokens[1].coluna, 3);
    }

    #[test]
    fn reconhece_declaracao_e_terminador() {
        let tokens = Lexer::novo("variavel nome: texto = \"Nebula\";")
            .tokenizar()
            .unwrap();

        assert_eq!(tokens[0].valor, "variavel");
        assert_eq!(tokens[1].valor, "nome");
        assert_eq!(tokens[2].valor, ":");
        assert_eq!(tokens[3].valor, "texto");
        assert_eq!(tokens[4].valor, "=");
        assert_eq!(
            tokens[5].literal,
            Some(ValorLiteral::Texto("Nebula".to_string()))
        );
        assert_eq!(tokens[6].valor, ";");
        assert_eq!(tokens[7].tipo, TipoToken::FimArquivo);
    }

    #[test]
    fn reconhece_operadores_compostos() {
        let tokens = Lexer::novo("== != <= >= ->").tokenizar().unwrap();

        let valores: Vec<&str> = tokens
            .iter()
            .take(5)
            .map(|token| token.valor.as_str())
            .collect();
        assert_eq!(valores, vec!["==", "!=", "<=", ">=", "->"]);
    }

    #[test]
    fn ignora_comentarios() {
        let tokens = Lexer::novo("variavel a: i32 = 1; // linha\n/* bloco */ a = 2;")
            .tokenizar()
            .unwrap();

        assert!(!tokens.iter().any(|token| token.valor == "bloco"));
        assert_eq!(tokens.iter().filter(|token| token.valor == ";").count(), 2);
    }

    #[test]
    fn reconhece_booleano_e_nulo() {
        let tokens = Lexer::novo("verdadeiro falso nulo").tokenizar().unwrap();
        assert_eq!(tokens[0].literal, Some(ValorLiteral::Booleano(true)));
        assert_eq!(tokens[1].literal, Some(ValorLiteral::Booleano(false)));
        assert_eq!(tokens[2].literal, Some(ValorLiteral::Nulo));
    }

    #[test]
    fn informa_texto_sem_fechamento() {
        let erro = Lexer::novo("\"Nebula").tokenizar().unwrap_err();
        assert!(erro.mensagem.contains("fechamento"));
        assert_eq!(erro.linha, 1);
    }
}
