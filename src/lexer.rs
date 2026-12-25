use crate::ast::{Intervalo, Posicao};
use crate::token::{TipoToken, Token, ValorLiteral};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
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

            if Self::inicio_identificador(caractere) {
                self.identificador()?;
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
                    self.operador_ou_seta()?;
                }
                '(' | ')' | '[' | ']' | '{' | '}' => self.delimitador(),
                ';' | ':' | ',' | '.' => self.pontuacao(),
                _ => {
                    return Err(self.erro(format!("Caractere inesperado: {caractere}")));
                }
            }
        }

        let posicao_final = Posicao::nova(self.linha, self.coluna, self.deslocamento_bytes);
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

        match caractere {
            '\n' => {
                self.linha += 1;
                self.coluna = 1;
            }
            '\r' if self.atual() != Some('\n') => {
                self.linha += 1;
                self.coluna = 1;
            }
            '\r' => {
                self.coluna += 1;
            }
            _ => {
                self.coluna += 1;
            }
        }

        Some(caractere)
    }

    fn erro(&self, mensagem: impl Into<String>) -> ErroLexico {
        self.erro_em(mensagem, self.linha, self.coluna)
    }

    fn erro_em(&self, mensagem: impl Into<String>, linha: usize, coluna: usize) -> ErroLexico {
        ErroLexico {
            mensagem: mensagem.into(),
            linha,
            coluna,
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

    fn inicio_identificador(caractere: char) -> bool {
        caractere.is_alphabetic() || caractere == '_'
    }

    fn identificador(&mut self) -> Result<(), ErroLexico> {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        let inicio = self.posicao;

        while let Some(caractere) = self.atual() {
            if caractere.is_alphabetic() || caractere.is_ascii_digit() || caractere == '_' {
                self.avancar();
            } else {
                break;
            }
        }

        let valor: String = self.caracteres[inicio..self.posicao].iter().collect();
        let tipo = if Self::eh_palavra_reservada(&valor) {
            TipoToken::PalavraReservada
        } else if let Some(sufixo) = valor.strip_prefix("lista_") {
            if sufixo
                .chars()
                .next()
                .is_some_and(Self::inicio_identificador)
            {
                TipoToken::TipoLista
            } else {
                return Err(self.erro_em("Tipo de lista incompleto ou invalido", linha, coluna));
            }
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
        Ok(())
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

    fn comentario_linha(&mut self) {
        while let Some(caractere) = self.atual() {
            if caractere == '\n' || caractere == '\r' {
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

        Err(self.erro_em(
            "Comentario de bloco nao foi fechado",
            linha_inicio,
            coluna_inicio,
        ))
    }

    fn numero(&mut self) -> Result<(), ErroLexico> {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        let inicio = self.posicao;

        self.consumir_digitos_numericos(linha, coluna)?;

        let mut decimal = false;
        if self.atual() == Some('.') {
            if !matches!(self.proximo(), Some(c) if c.is_ascii_digit()) {
                return Err(self.erro_em(
                    "Literal decimal precisa de digitos depois do ponto",
                    linha,
                    coluna,
                ));
            }

            decimal = true;
            self.avancar();
            self.consumir_digitos_numericos(linha, coluna)?;
        }

        if matches!(self.atual(), Some(c) if Self::inicio_identificador(c) || c == '.') {
            return Err(self.erro_em(
                "Literal numerico possui sufixo ou pontuacao invalida",
                linha,
                coluna,
            ));
        }

        let valor: String = self.caracteres[inicio..self.posicao].iter().collect();
        let normalizado = valor.replace('_', "");

        if decimal {
            let numero = normalizado.parse::<f64>().map_err(|_| {
                self.erro_em(format!("Literal decimal invalido: {valor}"), linha, coluna)
            })?;

            if !numero.is_finite() {
                return Err(self.erro_em(
                    format!("Literal decimal fora do intervalo suportado: {valor}"),
                    linha,
                    coluna,
                ));
            }

            self.adicionar(
                TipoToken::Decimal,
                valor,
                linha,
                coluna,
                deslocamento_inicio,
                Some(ValorLiteral::Decimal(numero)),
            );
        } else {
            let numero = normalizado.parse::<i128>().map_err(|_| {
                self.erro_em(
                    format!("Literal inteiro fora do intervalo suportado: {valor}"),
                    linha,
                    coluna,
                )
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

    fn consumir_digitos_numericos(
        &mut self,
        linha: usize,
        coluna: usize,
    ) -> Result<(), ErroLexico> {
        let inicio = self.posicao;

        while matches!(self.atual(), Some(c) if c.is_ascii_digit() || c == '_') {
            self.avancar();
        }

        let sequencia: String = self.caracteres[inicio..self.posicao].iter().collect();
        let bytes = sequencia.as_bytes();
        let separadores_validos = !bytes.is_empty()
            && bytes.first().is_some_and(|digito| digito.is_ascii_digit())
            && bytes.last().is_some_and(|digito| digito.is_ascii_digit())
            && !sequencia.contains("__");

        if !separadores_validos {
            return Err(self.erro_em("Separador '_' deve ficar entre digitos", linha, coluna));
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
                '\n' | '\r' => {
                    return Err(self.erro_em(
                        "Texto nao pode atravessar uma linha sem escape",
                        linha,
                        coluna,
                    ));
                }
                _ => {
                    valor.push(caractere);
                    self.avancar();
                }
            }
        }

        Err(self.erro_em("Texto sem aspas de fechamento", linha, coluna))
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
            Some('\'') | Some('\n') | Some('\r') | None => {
                return Err(self.erro_em("Literal de caractere invalido", linha, coluna));
            }
            Some(caractere) => {
                self.avancar();
                caractere
            }
        };

        if self.atual() != Some('\'') {
            return Err(self.erro_em(
                "Literal de caractere deve conter exatamente um caractere",
                linha,
                coluna,
            ));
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
            Some(_) => Err(self.erro_em("Sequencia de escape nao reconhecida", linha, coluna)),
            None => Err(self.erro_em("Escape incompleto", linha, coluna)),
        }
    }

    fn operador_ou_seta(&mut self) -> Result<(), ErroLexico> {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        let primeiro = self
            .avancar()
            .ok_or_else(|| self.erro("Operador inesperado"))?;

        if (primeiro == '<' && self.atual() == Some('<'))
            || (primeiro == '>' && self.atual() == Some('>'))
        {
            return Err(self.erro_em(
                "Deslocamento de bits nao pertence aos operadores da Fase 1",
                linha,
                coluna,
            ));
        }

        let valor = if primeiro == '-' && self.atual() == Some('>') {
            self.avancar();
            "->".to_string()
        } else if matches!(primeiro, '=' | '!' | '<' | '>') && self.atual() == Some('=') {
            self.avancar();
            format!("{primeiro}=")
        } else {
            primeiro.to_string()
        };

        if valor == "!" {
            return Err(self.erro_em(
                "Operador '!' isolado nao existe na Fase 1; use 'nao' ou '!='",
                linha,
                coluna,
            ));
        }

        let tipo = if valor == "->" {
            TipoToken::Pontuacao
        } else {
            TipoToken::Operador
        };

        self.adicionar(tipo, valor, linha, coluna, deslocamento_inicio, None);
        Ok(())
    }

    fn delimitador(&mut self) {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        if let Some(valor) = self.avancar() {
            self.adicionar(
                TipoToken::Delimitador,
                valor.to_string(),
                linha,
                coluna,
                deslocamento_inicio,
                None,
            );
        }
    }

    fn pontuacao(&mut self) {
        let linha = self.linha;
        let coluna = self.coluna;
        let deslocamento_inicio = self.deslocamento_bytes;
        if let Some(valor) = self.avancar() {
            self.adicionar(
                TipoToken::Pontuacao,
                valor.to_string(),
                linha,
                coluna,
                deslocamento_inicio,
                None,
            );
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn valores(codigo: &str) -> Vec<String> {
        Lexer::novo(codigo)
            .tokenizar()
            .expect("o codigo de teste deve ser valido")
            .into_iter()
            .map(|token| token.valor)
            .collect()
    }

    fn erro(codigo: &str) -> ErroLexico {
        Lexer::novo(codigo)
            .tokenizar()
            .expect_err("o codigo de teste deve ser invalido")
    }

    #[test]
    fn preserva_intervalos_em_bytes_utf8_e_colunas_unicode() {
        let tokens = Lexer::novo("á x").tokenizar().expect("tokens validos");

        assert_eq!(tokens[0].intervalo.inicio.deslocamento, 0);
        assert_eq!(tokens[0].intervalo.fim.deslocamento, 2);
        assert_eq!(tokens[1].intervalo.inicio.deslocamento, 3);
        assert_eq!(tokens[1].intervalo.fim.deslocamento, 4);
        assert_eq!(tokens[1].linha, 1);
        assert_eq!(tokens[1].coluna, 3);
    }

    #[test]
    fn identificadores_aceitam_digitos_ascii_apos_letras() {
        let tokens = Lexer::novo("nome2 nome_3")
            .tokenizar()
            .expect("identificadores validos");

        assert_eq!(tokens[0].tipo, TipoToken::Identificador);
        assert_eq!(tokens[1].tipo, TipoToken::Identificador);
    }

    #[test]
    fn identificadores_nao_aceitam_digitos_unicode_fora_da_gramatica() {
        assert!(Lexer::novo("nome٢").tokenizar().is_err());
    }

    #[test]
    fn calcula_linhas_com_lf_crlf_e_cr() {
        for codigo in ["a\nb", "a\r\nb", "a\rb"] {
            let tokens = Lexer::novo(codigo).tokenizar().expect("tokens validos");
            assert_eq!(tokens[1].linha, 2);
            assert_eq!(tokens[1].coluna, 1);
        }
    }

    #[test]
    fn reconhece_palavras_reservadas_da_fase_um() {
        let palavras = "variavel var constante const global publico pub privado priv modulo importar estrutura sinonimo sin funcao retornar retorne volte voltar se senao enquanto para em parar pare continuar continue continua prossiga combinar caso padrao verdadeiro falso nulo e ou nao exibir mostrar escrever emitir saida leitura escrita argumentos_cli lista texto caractere car booleano vazio i8 i16 i32 i64 u8 u16 u32 u64 d32 d64 inteiro_i8 inteiro_i16 inteiro_i32 inteiro_i64 inteiro_u8 inteiro_u16 inteiro_u32 inteiro_u64";
        let tokens = Lexer::novo(palavras).tokenizar().expect("tokens validos");

        assert!(
            tokens
                .iter()
                .take_while(|token| token.tipo != TipoToken::FimArquivo)
                .all(|token| token.tipo == TipoToken::PalavraReservada)
        );
    }

    #[test]
    fn reconhece_tipos_de_lista_com_token_dedicado() {
        let tokens = Lexer::novo("lista_i32 lista_texto lista_lista_i32 lista_Pessoa")
            .tokenizar()
            .expect("tipos de lista validos");

        for token in tokens.iter().take(4) {
            assert_eq!(token.tipo, TipoToken::TipoLista);
        }
        assert_eq!(tokens[0].valor, "lista_i32");
        assert_eq!(tokens[2].valor, "lista_lista_i32");
    }

    #[test]
    fn rejeita_prefixo_de_lista_sem_tipo() {
        for codigo in ["lista_", "lista_1"] {
            let erro = erro(codigo);
            assert!(erro.mensagem.contains("Tipo de lista"));
        }
    }

    #[test]
    fn identificadores_preservam_grafia_e_unicode() {
        let tokens = Lexer::novo("nome_usuario nomeUsuario NomeUsuario ação2")
            .tokenizar()
            .expect("identificadores validos");

        for token in tokens.iter().take(4) {
            assert_eq!(token.tipo, TipoToken::Identificador);
        }
        assert_eq!(tokens[3].valor, "ação2");
    }

    #[test]
    fn reconhece_declaracao_literal_e_terminador() {
        let tokens = Lexer::novo("variavel nome: texto = \"Nebula\";")
            .tokenizar()
            .expect("declaracao valida");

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
    fn reconhece_inteiros_com_separadores_validos() {
        let tokens = Lexer::novo("0 123 1_000 12_34")
            .tokenizar()
            .expect("inteiros validos");

        assert_eq!(tokens[0].literal, Some(ValorLiteral::Inteiro(0)));
        assert_eq!(tokens[1].literal, Some(ValorLiteral::Inteiro(123)));
        assert_eq!(tokens[2].literal, Some(ValorLiteral::Inteiro(1000)));
        assert_eq!(tokens[3].literal, Some(ValorLiteral::Inteiro(1234)));
    }

    #[test]
    fn reconhece_decimais_com_separadores_validos() {
        let tokens = Lexer::novo("12.50 1_000.2_5")
            .tokenizar()
            .expect("decimais validos");

        assert_eq!(tokens[0].literal, Some(ValorLiteral::Decimal(12.5)));
        assert_eq!(tokens[1].literal, Some(ValorLiteral::Decimal(1000.25)));
    }

    #[test]
    fn rejeita_separadores_numericos_invalidos() {
        for codigo in ["1_", "1__2", "1._2", "1.2_"] {
            assert!(
                Lexer::novo(codigo).tokenizar().is_err(),
                "deveria rejeitar {codigo}"
            );
        }
    }

    #[test]
    fn rejeita_sufixos_e_pontos_numericos_invalidos() {
        for codigo in ["123abc", "1.", "1.2.3", "1e3"] {
            assert!(Lexer::novo(codigo).tokenizar().is_err(), "{codigo}");
        }
    }

    #[test]
    fn rejeita_inteiro_fora_de_i128() {
        let erro = erro("999999999999999999999999999999999999999999");
        assert!(erro.mensagem.contains("intervalo suportado"));
        assert_eq!(erro.linha, 1);
        assert_eq!(erro.coluna, 1);
    }

    #[test]
    fn reconhece_escapes_de_texto() {
        let tokens = Lexer::novo(r#""a\nb\tc\r\"\'\\""#)
            .tokenizar()
            .expect("texto com escapes valido");

        assert_eq!(
            tokens[0].literal,
            Some(ValorLiteral::Texto("a\nb\tc\r\"'\\".to_string()))
        );
    }

    #[test]
    fn rejeita_escape_desconhecido_e_texto_multilinha() {
        assert!(erro(r#""abc\q""#).mensagem.contains("escape"));
        assert!(erro("\"abc\ndef\"").mensagem.contains("linha"));
    }

    #[test]
    fn reconhece_caracteres_unicode_e_escapados() {
        let tokens = Lexer::novo("'N' 'ç' '\\n'")
            .tokenizar()
            .expect("caracteres validos");

        assert_eq!(tokens[0].literal, Some(ValorLiteral::Caractere('N')));
        assert_eq!(tokens[1].literal, Some(ValorLiteral::Caractere('ç')));
        assert_eq!(tokens[2].literal, Some(ValorLiteral::Caractere('\n')));
    }

    #[test]
    fn rejeita_caractere_vazio_ou_com_mais_de_um_escalar() {
        for codigo in ["''", "'ab'", "'a", "'\\q'"] {
            assert!(Lexer::novo(codigo).tokenizar().is_err(), "{codigo}");
        }
    }

    #[test]
    fn reconhece_operadores_compostos_e_seta() {
        let tokens = Lexer::novo("= == != < > <= >= + - * / % ->")
            .tokenizar()
            .expect("operadores validos");

        let encontrados: Vec<(TipoToken, String)> = tokens
            .into_iter()
            .take(12)
            .map(|token| (token.tipo, token.valor))
            .collect();

        assert_eq!(
            encontrados,
            vec![
                (TipoToken::Operador, "=".to_string()),
                (TipoToken::Operador, "==".to_string()),
                (TipoToken::Operador, "!=".to_string()),
                (TipoToken::Operador, "<".to_string()),
                (TipoToken::Operador, ">".to_string()),
                (TipoToken::Operador, "<=".to_string()),
                (TipoToken::Operador, ">=".to_string()),
                (TipoToken::Operador, "+".to_string()),
                (TipoToken::Operador, "-".to_string()),
                (TipoToken::Operador, "*".to_string()),
                (TipoToken::Operador, "/".to_string()),
                (TipoToken::Operador, "%".to_string()),
            ]
        );
        assert_eq!(valores("->")[0], "->");
    }

    #[test]
    fn rejeita_operador_nao_definido_na_fase_um() {
        for codigo in ["!", "&", "|", "^", "~", "<<", ">>", "&&", "||"] {
            assert!(Lexer::novo(codigo).tokenizar().is_err(), "{codigo}");
        }
    }

    #[test]
    fn reconhece_todos_os_delimitadores_e_sinais_de_pontuacao() {
        assert_eq!(
            valores("( ) [ ] { } ; : , ."),
            vec!["(", ")", "[", "]", "{", "}", ";", ":", ",", ".", ""]
        );
    }

    #[test]
    fn ignora_comentarios_de_linha_e_bloco() {
        let tokens = Lexer::novo("variavel a: i32 = 1; // comentario\n/* bloco */ a = 2;")
            .tokenizar()
            .expect("comentarios validos");

        assert!(!tokens.iter().any(|token| token.valor == "bloco"));
        assert_eq!(tokens.iter().filter(|token| token.valor == ";").count(), 2);
    }

    #[test]
    fn informa_comentario_de_bloco_nao_terminado() {
        let erro = erro("/* comentario");
        assert!(erro.mensagem.contains("nao foi fechado"));
        assert_eq!(erro.linha, 1);
        assert_eq!(erro.coluna, 1);
    }

    #[test]
    fn fim_de_arquivo_tem_intervalo_vazio_na_posicao_final() {
        let tokens = Lexer::novo("abc\n").tokenizar().expect("codigo valido");
        let fim = tokens.last().expect("token EOF");

        assert_eq!(fim.tipo, TipoToken::FimArquivo);
        assert_eq!(fim.intervalo.inicio, fim.intervalo.fim);
        assert_eq!(fim.intervalo.inicio.linha, 2);
        assert_eq!(fim.intervalo.inicio.coluna, 1);
        assert_eq!(fim.intervalo.inicio.deslocamento, 4);
    }

    #[test]
    fn erros_apontam_a_posicao_do_inicio_do_literal() {
        let erro = erro("variavel x = \"texto");
        assert_eq!(erro.linha, 1);
        assert_eq!(erro.coluna, 14);
    }
}
