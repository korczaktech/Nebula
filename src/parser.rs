use crate::ast::*;
use crate::lexer::{ErroLexico, Lexer};
use crate::token::{TipoToken, Token, ValorLiteral};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErroAnalise {
    pub mensagem: String,
    pub linha: usize,
    pub coluna: usize,
}

impl ErroAnalise {
    fn novo(mensagem: impl Into<String>, token: &Token) -> Self {
        Self {
            mensagem: mensagem.into(),
            linha: token.linha,
            coluna: token.coluna,
        }
    }
}

impl From<ErroLexico> for ErroAnalise {
    fn from(erro: ErroLexico) -> Self {
        Self {
            mensagem: erro.mensagem,
            linha: erro.linha,
            coluna: erro.coluna,
        }
    }
}

impl fmt::Display for ErroAnalise {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} na linha {}, coluna {}",
            self.mensagem, self.linha, self.coluna
        )
    }
}

impl std::error::Error for ErroAnalise {}

pub fn analisar(codigo: &str) -> Result<Programa, ErroAnalise> {
    let tokens = Lexer::novo(codigo).tokenizar()?;
    Parser::novo(tokens).analisar_programa()
}

pub struct Parser {
    tokens: Vec<Token>,
    indice: usize,
    profundidade_lacos: usize,
}

impl Parser {
    pub fn novo(mut tokens: Vec<Token>) -> Self {
        if tokens
            .last()
            .is_none_or(|token| token.tipo != TipoToken::FimArquivo)
        {
            let posicao = tokens
                .last()
                .map(|token| token.intervalo.fim)
                .unwrap_or_else(|| Posicao::nova(1, 1, 0));
            tokens.push(Token::novo_com_intervalo(
                TipoToken::FimArquivo,
                "",
                Intervalo::vazio(posicao),
            ));
        }
        Self {
            tokens,
            indice: 0,
            profundidade_lacos: 0,
        }
    }

    pub fn analisar_programa(mut self) -> Result<Programa, ErroAnalise> {
        let inicio = self.atual().intervalo.inicio;
        let mut itens = Vec::new();

        while !self.eh_fim() {
            let antes = self.indice;
            if self.eh("importar") {
                itens.push(Item::Declaracao(self.importacao()?));
            } else if self.inicia_declaracao() || self.eh("global") || self.eh_visibilidade() {
                itens.push(Item::Declaracao(self.declaracao(true)?));
            } else {
                itens.push(Item::Instrucao(self.instrucao()?));
            }
            if self.indice == antes {
                return Err(self.erro("O Parser nao conseguiu avancar nesta construcao."));
            }
        }

        let fim = self.atual().intervalo.fim;
        Ok(Programa::novo(itens, Intervalo::novo(inicio, fim)))
    }

    fn atual(&self) -> &Token {
        self.tokens
            .get(self.indice)
            .or_else(|| self.tokens.last())
            .expect("o Lexer sempre fornece o token de fim de arquivo")
    }

    fn anterior(&self) -> &Token {
        self.tokens
            .get(self.indice.saturating_sub(1))
            .unwrap_or_else(|| self.atual())
    }

    fn avancar(&mut self) -> Token {
        let token = self.atual().clone();
        if token.tipo != TipoToken::FimArquivo {
            self.indice += 1;
        }
        token
    }

    fn eh_fim(&self) -> bool {
        self.atual().tipo == TipoToken::FimArquivo
    }

    fn eh(&self, valor: &str) -> bool {
        self.atual().valor == valor
            && matches!(
                self.atual().tipo,
                TipoToken::PalavraReservada
                    | TipoToken::Operador
                    | TipoToken::Delimitador
                    | TipoToken::Pontuacao
            )
    }

    fn eh_tipo(&self, tipo: TipoToken) -> bool {
        self.atual().tipo == tipo
    }

    fn conferir(&mut self, valor: &str) -> bool {
        if self.eh(valor) {
            self.avancar();
            true
        } else {
            false
        }
    }

    fn esperar(&mut self, valor: &str) -> Result<Token, ErroAnalise> {
        if self.eh(valor) {
            Ok(self.avancar())
        } else {
            Err(self.erro(format!(
                "Esperado '{valor}', encontrado {}.",
                self.descricao_atual()
            )))
        }
    }

    fn esperar_identificador(&mut self) -> Result<Token, ErroAnalise> {
        if self.eh_tipo(TipoToken::Identificador) {
            Ok(self.avancar())
        } else {
            Err(self.erro(format!(
                "Esperado identificador, encontrado {}.",
                self.descricao_atual()
            )))
        }
    }

    fn erro(&self, mensagem: impl Into<String>) -> ErroAnalise {
        ErroAnalise::novo(mensagem, self.atual())
    }

    fn descricao_atual(&self) -> String {
        if self.eh_fim() {
            "fim do arquivo".to_string()
        } else {
            format!("'{}'", self.atual().valor)
        }
    }

    fn intervalo_desde(&self, inicio: Posicao) -> Intervalo {
        Intervalo::novo(inicio, self.anterior().intervalo.fim)
    }

    fn inicia_declaracao(&self) -> bool {
        self.eh_tipo(TipoToken::PalavraReservada)
            && matches!(
                self.atual().valor.as_str(),
                "variavel"
                    | "var"
                    | "constante"
                    | "const"
                    | "modulo"
                    | "estrutura"
                    | "sinonimo"
                    | "sin"
                    | "funcao"
            )
    }

    fn eh_visibilidade(&self) -> bool {
        self.eh_tipo(TipoToken::PalavraReservada)
            && matches!(
                self.atual().valor.as_str(),
                "publico" | "pub" | "privado" | "priv"
            )
    }

    fn modificadores(&mut self, permite_global: bool) -> Result<Modificadores, ErroAnalise> {
        let mut modificadores = Modificadores::default();
        if self.eh_visibilidade() {
            let token = self.avancar();
            modificadores.visibilidade = match token.valor.as_str() {
                "publico" | "pub" => Visibilidade::Publica,
                "privado" | "priv" => Visibilidade::Privada,
                _ => {
                    return Err(ErroAnalise::novo(
                        "Modificador de visibilidade invalido.",
                        &token,
                    ));
                }
            };
        }

        if self.eh_visibilidade() {
            return Err(self.erro("Uma declaracao aceita apenas um modificador de visibilidade."));
        }

        if self.conferir("global") {
            if !permite_global {
                return Err(self.erro("'global' so pode modificar variaveis e constantes globais."));
            }
            modificadores.armazenamento = Armazenamento::Global;
        }

        if self.eh_visibilidade() {
            return Err(self.erro("A visibilidade deve aparecer antes de 'global'."));
        }

        Ok(modificadores)
    }

    fn declaracao(&mut self, nivel_modulo: bool) -> Result<Declaracao, ErroAnalise> {
        let inicio = self.atual().intervalo.inicio;
        let modificadores = self.modificadores(nivel_modulo)?;
        if !self.eh_tipo(TipoToken::PalavraReservada) {
            return Err(self.erro("Esperada palavra-chave de declaracao."));
        }

        match self.atual().valor.as_str() {
            "variavel" | "var" => {
                if !nivel_modulo && modificadores.armazenamento == Armazenamento::Global {
                    return Err(self.erro("'global' nao e permitido em declaracoes locais."));
                }
                self.declaracao_variavel(modificadores, inicio)
                    .map(Declaracao::Variavel)
            }
            "constante" | "const" => self
                .declaracao_constante(modificadores, inicio)
                .map(Declaracao::Constante),
            "modulo" => {
                if modificadores.armazenamento == Armazenamento::Global {
                    return Err(self.erro("Modulo nao aceita o modificador 'global'."));
                }
                self.modulo(modificadores, inicio).map(Declaracao::Modulo)
            }
            "estrutura" => {
                if modificadores.armazenamento == Armazenamento::Global {
                    return Err(self.erro("Estrutura nao aceita o modificador 'global'."));
                }
                self.estrutura(modificadores, inicio)
                    .map(Declaracao::Estrutura)
            }
            "sinonimo" | "sin" => {
                if modificadores.armazenamento == Armazenamento::Global {
                    return Err(self.erro("Enumeracao nao aceita o modificador 'global'."));
                }
                self.enumeracao(modificadores, inicio)
                    .map(Declaracao::Enumeracao)
            }
            "funcao" => {
                if modificadores.armazenamento == Armazenamento::Global {
                    return Err(self.erro("Funcao nao aceita o modificador 'global'."));
                }
                self.funcao(modificadores, inicio).map(Declaracao::Funcao)
            }
            _ => Err(self.erro("Esperada uma declaracao valida apos os modificadores.")),
        }
    }

    fn declaracao_variavel(
        &mut self,
        modificadores: Modificadores,
        inicio: Posicao,
    ) -> Result<Variavel, ErroAnalise> {
        self.avancar();
        let nome = self.esperar_identificador()?.valor;
        self.esperar(":")?;
        let tipo = self.tipo()?;
        self.esperar("=")?;
        let inicializador = self.expressao()?;
        self.esperar(";")?;
        Ok(Variavel {
            nome,
            tipo,
            inicializador,
            modificadores,
            intervalo: self.intervalo_desde(inicio),
        })
    }

    fn declaracao_constante(
        &mut self,
        modificadores: Modificadores,
        inicio: Posicao,
    ) -> Result<Constante, ErroAnalise> {
        self.avancar();
        let nome = self.esperar_identificador()?.valor;
        self.esperar(":")?;
        let tipo = self.tipo()?;
        self.esperar("=")?;
        let valor = self.expressao()?;
        self.esperar(";")?;
        Ok(Constante {
            nome,
            tipo,
            valor,
            modificadores,
            intervalo: self.intervalo_desde(inicio),
        })
    }

    fn importacao(&mut self) -> Result<Declaracao, ErroAnalise> {
        let inicio = self.esperar("importar")?.intervalo.inicio;
        let biblioteca = self.esperar_identificador()?.valor;
        self.esperar("(")?;
        let recurso = self.esperar_identificador()?.valor;
        self.esperar(")")?;
        self.esperar(";")?;
        Ok(Declaracao::Importacao(Importacao {
            biblioteca,
            recurso,
            intervalo: self.intervalo_desde(inicio),
        }))
    }

    fn modulo(
        &mut self,
        modificadores: Modificadores,
        inicio: Posicao,
    ) -> Result<Modulo, ErroAnalise> {
        self.esperar("modulo")?;
        let nome = self.esperar_identificador()?.valor;
        self.esperar(":")?;
        self.esperar("{")?;
        let mut itens = Vec::new();

        while !self.eh("}") && !self.eh_fim() {
            let antes = self.indice;
            if self.eh("importar") {
                itens.push(Item::Declaracao(self.importacao()?));
            } else {
                if self.eh("modulo") {
                    return Err(
                        self.erro("Modulos nao podem ser declarados dentro de outro modulo.")
                    );
                }
                itens.push(Item::Declaracao(self.declaracao(true)?));
            }
            if antes == self.indice {
                return Err(self.erro("Declaracao de modulo sem progresso."));
            }
        }

        self.esperar("}")?;
        self.esperar(";")?;
        Ok(Modulo {
            nome,
            modificadores,
            itens,
            intervalo: self.intervalo_desde(inicio),
        })
    }

    fn estrutura(
        &mut self,
        modificadores: Modificadores,
        inicio: Posicao,
    ) -> Result<Estrutura, ErroAnalise> {
        self.esperar("estrutura")?;
        let nome = self.esperar_identificador()?.valor;
        self.esperar(":")?;
        self.esperar("{")?;
        let mut campos = Vec::new();

        if self.eh("}") {
            return Err(self.erro("Estrutura deve declarar ao menos um campo."));
        }

        loop {
            let inicio_campo = self.atual().intervalo.inicio;
            let nome_campo = self.esperar_identificador()?.valor;
            self.esperar(":")?;
            let tipo = self.tipo()?;
            campos.push(Campo {
                nome: nome_campo,
                tipo,
                intervalo: self.intervalo_desde(inicio_campo),
            });

            if self.conferir(",") {
                if self.eh(";") {
                    return Err(self.erro("O ultimo campo nao pode ter virgula antes de ';'."));
                }
            } else if self.eh(";") {
                break;
            } else {
                return Err(
                    self.erro("Esperada ',' entre campos ou ';' antes do fechamento da estrutura.")
                );
            }
        }

        self.esperar(";")?;
        self.esperar("}")?;
        self.esperar(";")?;
        Ok(Estrutura {
            nome,
            campos,
            modificadores,
            intervalo: self.intervalo_desde(inicio),
        })
    }

    fn enumeracao(
        &mut self,
        modificadores: Modificadores,
        inicio: Posicao,
    ) -> Result<Enumeracao, ErroAnalise> {
        let sinonimo = self.conferir("sinonimo");
        if !sinonimo {
            self.esperar("sin")?;
        }
        let nome = self.esperar_identificador()?.valor;
        self.esperar(":")?;
        self.esperar("{")?;
        let mut variantes = Vec::new();

        if self.eh("}") {
            return Err(self.erro("Enumeracao deve possuir ao menos uma variante."));
        }

        loop {
            let inicio_variante = self.atual().intervalo.inicio;
            let variante = self.esperar_identificador()?;
            variantes.push(VarianteEnumeracao {
                nome: variante.valor,
                intervalo: variante.intervalo,
            });

            if self.conferir(",") {
                if self.eh("}") {
                    if sinonimo {
                        break;
                    }
                    return Err(
                        self.erro("A forma 'sin' nao aceita virgula apos a ultima variante.")
                    );
                }
            } else if self.eh("}") {
                if sinonimo {
                    return Err(
                        self.erro("A forma 'sinonimo' exige virgula apos a ultima variante.")
                    );
                }
                break;
            } else {
                return Err(self.erro("Esperada ',' entre variantes de enumeracao."));
            }

            if self.indice == 0 {
                return Err(self.erro("Variante de enumeracao invalida."));
            }
            let _ = inicio_variante;
        }

        self.esperar("}")?;
        self.esperar(";")?;
        Ok(Enumeracao {
            nome,
            variantes,
            modificadores,
            intervalo: self.intervalo_desde(inicio),
        })
    }

    fn funcao(
        &mut self,
        modificadores: Modificadores,
        inicio: Posicao,
    ) -> Result<Funcao, ErroAnalise> {
        self.esperar("funcao")?;
        let nome = self.esperar_identificador()?.valor;
        self.esperar("(")?;
        let mut parametros = Vec::new();

        if !self.eh(")") {
            loop {
                let inicio_parametro = self.atual().intervalo.inicio;
                let nome_parametro = self.esperar_identificador()?.valor;
                self.esperar(":")?;
                let tipo = self.tipo()?;
                parametros.push(Parametro {
                    nome: nome_parametro,
                    tipo,
                    intervalo: self.intervalo_desde(inicio_parametro),
                });
                if !self.conferir(",") {
                    break;
                }
            }
        }

        self.esperar(")")?;
        let retorno = if self.conferir("->") {
            Some(self.tipo()?)
        } else {
            None
        };
        self.esperar(":")?;
        let corpo = self.bloco()?;
        self.esperar(";")?;
        Ok(Funcao {
            nome,
            parametros,
            retorno,
            corpo,
            modificadores,
            intervalo: self.intervalo_desde(inicio),
        })
    }

    fn tipo(&mut self) -> Result<Tipo, ErroAnalise> {
        let token = self.atual().clone();
        if token.tipo == TipoToken::TipoLista {
            self.avancar();
            return self.tipo_lista(&token.valor, &token);
        }

        let nome = self.avancar().valor;
        let tipo = match nome.as_str() {
            "i8" | "inteiro_i8" => Tipo::inteiro(true, LarguraInteiro::Bits8),
            "i16" | "inteiro_i16" => Tipo::inteiro(true, LarguraInteiro::Bits16),
            "i32" | "inteiro_i32" => Tipo::inteiro(true, LarguraInteiro::Bits32),
            "i64" | "inteiro_i64" => Tipo::inteiro(true, LarguraInteiro::Bits64),
            "u8" | "inteiro_u8" => Tipo::inteiro(false, LarguraInteiro::Bits8),
            "u16" | "inteiro_u16" => Tipo::inteiro(false, LarguraInteiro::Bits16),
            "u32" | "inteiro_u32" => Tipo::inteiro(false, LarguraInteiro::Bits32),
            "u64" | "inteiro_u64" => Tipo::inteiro(false, LarguraInteiro::Bits64),
            "d32" => Tipo::decimal(LarguraDecimal::Bits32),
            "d64" => Tipo::decimal(LarguraDecimal::Bits64),
            "booleano" => Tipo::Booleano,
            "caractere" | "car" => Tipo::Caractere,
            "texto" => Tipo::Texto,
            "vazio" => Tipo::Vazio,
            "nulo" => Tipo::Nulo,
            _ if token.tipo == TipoToken::Identificador => Tipo::nomeado(nome),
            _ => return Err(ErroAnalise::novo("Tipo invalido.", &token)),
        };
        Ok(tipo)
    }

    fn tipo_lista(&self, lexema: &str, token: &Token) -> Result<Tipo, ErroAnalise> {
        let sufixo = lexema
            .strip_prefix("lista_")
            .ok_or_else(|| ErroAnalise::novo("Token de lista sem prefixo 'lista_'.", token))?;
        let elemento = self.tipo_elemento_lista(sufixo, token)?;
        Ok(Tipo::lista(elemento))
    }

    fn tipo_elemento_lista(
        &self,
        nome: &str,
        token: &Token,
    ) -> Result<TipoElementoLista, ErroAnalise> {
        if let Some(sufixo) = nome.strip_prefix("lista_") {
            return Ok(TipoElementoLista::Lista(Box::new(
                self.tipo_elemento_lista(sufixo, token)?,
            )));
        }

        let tipo = match nome {
            "i8" | "inteiro_i8" => TipoElementoLista::Inteiro {
                sinalizado: true,
                largura: LarguraInteiro::Bits8,
            },
            "i16" | "inteiro_i16" => TipoElementoLista::Inteiro {
                sinalizado: true,
                largura: LarguraInteiro::Bits16,
            },
            "i32" | "inteiro_i32" => TipoElementoLista::Inteiro {
                sinalizado: true,
                largura: LarguraInteiro::Bits32,
            },
            "i64" | "inteiro_i64" => TipoElementoLista::Inteiro {
                sinalizado: true,
                largura: LarguraInteiro::Bits64,
            },
            "u8" | "inteiro_u8" => TipoElementoLista::Inteiro {
                sinalizado: false,
                largura: LarguraInteiro::Bits8,
            },
            "u16" | "inteiro_u16" => TipoElementoLista::Inteiro {
                sinalizado: false,
                largura: LarguraInteiro::Bits16,
            },
            "u32" | "inteiro_u32" => TipoElementoLista::Inteiro {
                sinalizado: false,
                largura: LarguraInteiro::Bits32,
            },
            "u64" | "inteiro_u64" => TipoElementoLista::Inteiro {
                sinalizado: false,
                largura: LarguraInteiro::Bits64,
            },
            "d32" => TipoElementoLista::Decimal {
                largura: LarguraDecimal::Bits32,
            },
            "d64" => TipoElementoLista::Decimal {
                largura: LarguraDecimal::Bits64,
            },
            "texto" => TipoElementoLista::Texto,
            "car" | "caractere" => TipoElementoLista::Caractere,
            "booleano" => TipoElementoLista::Booleano,
            nome if Self::nome_lista_valido(nome) => TipoElementoLista::Nomeado(nome.to_string()),
            _ => {
                return Err(ErroAnalise::novo(
                    format!("Tipo de elemento de lista invalido: '{nome}'."),
                    token,
                ));
            }
        };
        Ok(tipo)
    }

    fn nome_lista_valido(nome: &str) -> bool {
        let mut caracteres = nome.chars();
        matches!(caracteres.next(), Some(c) if c.is_alphabetic() || c == '_')
            && caracteres.all(|c| c.is_alphabetic() || c.is_ascii_digit() || c == '_')
            && !matches!(
                nome,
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
                    | "vazio"
            )
    }

    fn bloco(&mut self) -> Result<Bloco, ErroAnalise> {
        let abertura = self.esperar("{")?;
        let mut instrucoes = Vec::new();

        while !self.eh("}") && !self.eh_fim() {
            let antes = self.indice;
            instrucoes.push(self.instrucao()?);
            if antes == self.indice {
                return Err(self.erro("Instrucao sem progresso dentro do bloco."));
            }
        }

        self.esperar("}")?;
        Ok(Bloco::novo(
            instrucoes,
            self.intervalo_desde(abertura.intervalo.inicio),
        ))
    }

    fn instrucao(&mut self) -> Result<Instrucao, ErroAnalise> {
        if self.eh_tipo(TipoToken::PalavraReservada) {
            match self.atual().valor.as_str() {
                "variavel" | "var" => {
                    let inicio = self.atual().intervalo.inicio;
                    let variavel = self.declaracao_variavel(Modificadores::default(), inicio)?;
                    return Ok(Instrucao::Declaracao(Declaracao::Variavel(variavel)));
                }
                "constante" | "const" => {
                    let inicio = self.atual().intervalo.inicio;
                    let constante = self.declaracao_constante(Modificadores::default(), inicio)?;
                    return Ok(Instrucao::Declaracao(Declaracao::Constante(constante)));
                }
                "retornar" | "retorne" | "volte" | "voltar" => return self.retorno(),
                "exibir" | "mostrar" | "escrever" | "emitir" | "saida" => {
                    return self.exibicao();
                }
                "se" => return self.condicional(),
                "enquanto" => return self.enquanto(),
                "para" => return self.para(),
                "combinar" => return self.combinar(),
                "parar" | "pare" => return self.parar(),
                "continuar" | "continue" | "continua" | "prossiga" => {
                    return self.continuar();
                }
                _ => {}
            }
        }

        if self.eh("[") && self.proximo_eh_palavra("escrita") {
            return self.escrita_arquivo();
        }

        if self.eh("{") {
            let bloco = self.bloco()?;
            self.esperar(";")?;
            return Ok(Instrucao::Bloco(bloco));
        }

        self.instrucao_expressao_ou_atribuicao()
    }

    fn proximo_eh_palavra(&self, valor: &str) -> bool {
        self.tokens
            .get(self.indice + 1)
            .is_some_and(|token| token.tipo == TipoToken::PalavraReservada && token.valor == valor)
    }

    fn retorno(&mut self) -> Result<Instrucao, ErroAnalise> {
        let inicio = self.avancar().intervalo.inicio;
        let valor = if self.eh(";") {
            None
        } else {
            Some(self.expressao()?)
        };
        self.esperar(";")?;
        Ok(Instrucao::Retorno(Retorno {
            valor,
            intervalo: self.intervalo_desde(inicio),
        }))
    }

    fn exibicao(&mut self) -> Result<Instrucao, ErroAnalise> {
        let inicio = self.avancar().intervalo.inicio;
        let valor = self.expressao()?;
        self.esperar(";")?;
        Ok(Instrucao::Exibicao(Exibicao {
            valor,
            intervalo: self.intervalo_desde(inicio),
        }))
    }

    fn escrita_arquivo(&mut self) -> Result<Instrucao, ErroAnalise> {
        let inicio = self.esperar("[")?.intervalo.inicio;
        self.esperar("escrita")?;
        self.esperar("]")?;
        self.esperar("(")?;
        let caminho = self.expressao()?;
        self.esperar(",")?;
        let conteudo = self.expressao()?;
        self.esperar(")")?;
        self.esperar(";")?;
        Ok(Instrucao::EscritaArquivo(EscritaArquivo {
            caminho,
            conteudo,
            intervalo: self.intervalo_desde(inicio),
        }))
    }

    fn condicional(&mut self) -> Result<Instrucao, ErroAnalise> {
        let inicio = self.esperar("se")?.intervalo.inicio;
        self.esperar("(")?;
        let condicao = self.expressao()?;
        self.esperar(")")?;
        self.esperar(":")?;
        let corpo = self.bloco()?;
        self.esperar(";")?;
        let alternativa = if self.conferir("senao") {
            self.esperar(":")?;
            let bloco = self.bloco()?;
            self.esperar(";")?;
            Some(bloco)
        } else {
            None
        };
        Ok(Instrucao::Condicional(Condicional {
            condicao,
            corpo,
            alternativa,
            intervalo: self.intervalo_desde(inicio),
        }))
    }

    fn enquanto(&mut self) -> Result<Instrucao, ErroAnalise> {
        let inicio = self.esperar("enquanto")?.intervalo.inicio;
        self.esperar("(")?;
        let condicao = self.expressao()?;
        self.esperar(")")?;
        self.esperar(":")?;
        self.profundidade_lacos += 1;
        let corpo = self.bloco();
        self.profundidade_lacos -= 1;
        let corpo = corpo?;
        self.esperar(";")?;
        Ok(Instrucao::Enquanto(Enquanto {
            condicao,
            corpo,
            intervalo: self.intervalo_desde(inicio),
        }))
    }

    fn para(&mut self) -> Result<Instrucao, ErroAnalise> {
        let inicio = self.esperar("para")?.intervalo.inicio;
        self.esperar("(")?;
        let variavel = self.esperar_identificador()?.valor;
        self.esperar("em")?;
        let iteravel = self.expressao()?;
        self.esperar(")")?;
        self.esperar(":")?;
        self.profundidade_lacos += 1;
        let corpo = self.bloco();
        self.profundidade_lacos -= 1;
        let corpo = corpo?;
        self.esperar(";")?;
        Ok(Instrucao::Para(Para {
            variavel,
            iteravel,
            corpo,
            intervalo: self.intervalo_desde(inicio),
        }))
    }

    fn combinar(&mut self) -> Result<Instrucao, ErroAnalise> {
        let inicio = self.esperar("combinar")?.intervalo.inicio;
        let valor = self.expressao()?;
        self.esperar(":")?;
        self.esperar("{")?;
        let mut casos = Vec::new();
        let mut padrao = None;

        while !self.eh("}") && !self.eh_fim() {
            if self.conferir("caso") {
                let inicio_caso = self.anterior().intervalo.inicio;
                let valor_caso = self.expressao()?;
                self.esperar(":")?;
                let corpo = self.bloco()?;
                self.esperar(";")?;
                casos.push(Caso {
                    valor: valor_caso,
                    corpo,
                    intervalo: self.intervalo_desde(inicio_caso),
                });
            } else if self.conferir("padrao") {
                if padrao.is_some() {
                    return Err(
                        self.erro("A instrucao 'combinar' aceita apenas um bloco 'padrao'.")
                    );
                }
                self.esperar(":")?;
                padrao = Some(self.bloco()?);
                self.esperar(";")?;
                if !self.eh("}") {
                    return Err(self.erro("'padrao' deve ser o ultimo ramo de 'combinar'."));
                }
            } else {
                return Err(self.erro("Esperado 'caso', 'padrao' ou '}' em 'combinar'."));
            }
        }

        self.esperar("}")?;
        self.esperar(";")?;
        Ok(Instrucao::Combinar(Combinar {
            valor,
            casos,
            padrao,
            intervalo: self.intervalo_desde(inicio),
        }))
    }

    fn parar(&mut self) -> Result<Instrucao, ErroAnalise> {
        let token = self.avancar();
        if self.profundidade_lacos == 0 {
            return Err(ErroAnalise::novo(
                "'parar' so pode ser usado dentro de um laco.",
                &token,
            ));
        }
        self.esperar(";")?;
        Ok(Instrucao::Parar(
            self.intervalo_desde(token.intervalo.inicio),
        ))
    }

    fn continuar(&mut self) -> Result<Instrucao, ErroAnalise> {
        let token = self.avancar();
        if self.profundidade_lacos == 0 {
            return Err(ErroAnalise::novo(
                "'continuar' so pode ser usado dentro de um laco.",
                &token,
            ));
        }
        self.esperar(";")?;
        Ok(Instrucao::Continuar(
            self.intervalo_desde(token.intervalo.inicio),
        ))
    }

    fn instrucao_expressao_ou_atribuicao(&mut self) -> Result<Instrucao, ErroAnalise> {
        let expressao = self.expressao()?;
        if self.conferir("=") {
            if !Self::alvo_atribuicao_valido(&expressao) {
                return Err(ErroAnalise::novo(
                    "O lado esquerdo de uma atribuicao deve ser identificador, membro ou indice.",
                    self.anterior(),
                ));
            }
            let inicio = expressao.intervalo.inicio;
            let valor = self.expressao()?;
            self.esperar(";")?;
            let nome = Self::nome_raiz(&expressao).unwrap_or_default();
            return Ok(Instrucao::Atribuicao(Atribuicao {
                nome,
                alvo: expressao,
                valor,
                intervalo: self.intervalo_desde(inicio),
            }));
        }

        self.esperar(";")?;
        if !Self::expressao_e_chamada_ou_construtor(&expressao) {
            return Err(ErroAnalise::novo(
                "Uma instrucao de expressao deve ser chamada de funcao ou construtor de estrutura.",
                self.anterior(),
            ));
        }
        Ok(Instrucao::Expressao(expressao))
    }

    fn alvo_atribuicao_valido(expressao: &Expressao) -> bool {
        match &expressao.tipo {
            ExpressaoTipo::Identificador(_) => true,
            ExpressaoTipo::AcessoMembro { objeto, .. } => Self::alvo_atribuicao_valido(objeto),
            ExpressaoTipo::AcessoIndice { objeto, .. } => Self::alvo_atribuicao_valido(objeto),
            _ => false,
        }
    }

    fn nome_raiz(expressao: &Expressao) -> Option<String> {
        match &expressao.tipo {
            ExpressaoTipo::Identificador(nome) => Some(nome.clone()),
            ExpressaoTipo::AcessoMembro { objeto, .. }
            | ExpressaoTipo::AcessoIndice { objeto, .. } => Self::nome_raiz(objeto),
            _ => None,
        }
    }

    fn expressao_e_chamada_ou_construtor(expressao: &Expressao) -> bool {
        match &expressao.tipo {
            ExpressaoTipo::ConstrutorEstrutura { .. } => true,
            ExpressaoTipo::Chamada { chamada, .. } => Self::base_de_chamada_valida(chamada),
            ExpressaoTipo::AcessoMembro { objeto, .. }
            | ExpressaoTipo::AcessoIndice { objeto, .. } => Self::expressao_e_chamada(objeto),
            _ => false,
        }
    }

    fn expressao_e_chamada(expressao: &Expressao) -> bool {
        match &expressao.tipo {
            ExpressaoTipo::Chamada { chamada, .. } => Self::base_de_chamada_valida(chamada),
            ExpressaoTipo::AcessoMembro { objeto, .. }
            | ExpressaoTipo::AcessoIndice { objeto, .. } => Self::expressao_e_chamada(objeto),
            _ => false,
        }
    }

    fn base_de_chamada_valida(expressao: &Expressao) -> bool {
        match &expressao.tipo {
            ExpressaoTipo::Identificador(_) => true,
            ExpressaoTipo::AcessoMembro { objeto, .. }
            | ExpressaoTipo::AcessoIndice { objeto, .. }
            | ExpressaoTipo::Chamada {
                chamada: objeto, ..
            } => Self::base_de_chamada_valida(objeto),
            _ => false,
        }
    }

    fn expressao(&mut self) -> Result<Expressao, ErroAnalise> {
        self.expressao_precedencia(1)
    }

    fn expressao_precedencia(&mut self, minima: u8) -> Result<Expressao, ErroAnalise> {
        let mut esquerda = self.unaria()?;

        while let Some((operador, precedencia)) = self.operador_atual() {
            if precedencia < minima {
                break;
            }
            self.avancar();
            let direita = self.expressao_precedencia(precedencia + 1)?;
            let intervalo = esquerda.intervalo.unir(direita.intervalo);
            esquerda = Expressao::binaria(esquerda, operador, direita, intervalo);
        }

        Ok(esquerda)
    }

    fn operador_atual(&self) -> Option<(OperadorBinario, u8)> {
        if !matches!(
            self.atual().tipo,
            TipoToken::Operador | TipoToken::PalavraReservada
        ) {
            return None;
        }
        match self.atual().valor.as_str() {
            "ou" => Some((OperadorBinario::Ou, 1)),
            "e" => Some((OperadorBinario::E, 2)),
            "==" => Some((OperadorBinario::Igual, 3)),
            "!=" => Some((OperadorBinario::Diferente, 3)),
            "<" => Some((OperadorBinario::Menor, 4)),
            ">" => Some((OperadorBinario::Maior, 4)),
            "<=" => Some((OperadorBinario::MenorOuIgual, 4)),
            ">=" => Some((OperadorBinario::MaiorOuIgual, 4)),
            "+" => Some((OperadorBinario::Soma, 5)),
            "-" => Some((OperadorBinario::Subtracao, 5)),
            "*" => Some((OperadorBinario::Multiplicacao, 6)),
            "/" => Some((OperadorBinario::Divisao, 6)),
            "%" => Some((OperadorBinario::Modulo, 6)),
            _ => None,
        }
    }

    fn unaria(&mut self) -> Result<Expressao, ErroAnalise> {
        let operador = if matches!(
            self.atual().tipo,
            TipoToken::Operador | TipoToken::PalavraReservada
        ) {
            match self.atual().valor.as_str() {
                "nao" => Some(OperadorUnario::Nao),
                "-" => Some(OperadorUnario::Negativo),
                "+" => Some(OperadorUnario::Positivo),
                _ => None,
            }
        } else {
            None
        };

        if let Some(operador) = operador {
            let inicio = self.avancar().intervalo.inicio;
            let operando = self.unaria()?;
            let intervalo = Intervalo::novo(inicio, operando.intervalo.fim);
            Ok(Expressao::nova(
                ExpressaoTipo::Unaria {
                    operador,
                    operando: Box::new(operando),
                },
                intervalo,
            ))
        } else {
            self.posfixa()
        }
    }

    fn posfixa(&mut self) -> Result<Expressao, ErroAnalise> {
        let mut expressao = self.atomo()?;

        loop {
            if self.conferir(".") {
                let membro = self.esperar_identificador()?.valor;
                let intervalo =
                    Intervalo::novo(expressao.intervalo.inicio, self.anterior().intervalo.fim);
                expressao = Expressao::nova(
                    ExpressaoTipo::AcessoMembro {
                        objeto: Box::new(expressao),
                        membro,
                    },
                    intervalo,
                );
            } else if self.conferir("[") {
                let indice = self.expressao()?;
                self.esperar("]")?;
                let intervalo =
                    Intervalo::novo(expressao.intervalo.inicio, self.anterior().intervalo.fim);
                expressao = Expressao::nova(
                    ExpressaoTipo::AcessoIndice {
                        objeto: Box::new(expressao),
                        indice: Box::new(indice),
                    },
                    intervalo,
                );
            } else if self.conferir("(") {
                let argumentos = self.argumentos_ate_fechamento()?;
                self.esperar(")")?;
                let intervalo =
                    Intervalo::novo(expressao.intervalo.inicio, self.anterior().intervalo.fim);
                expressao = Expressao::nova(
                    ExpressaoTipo::Chamada {
                        chamada: Box::new(expressao),
                        argumentos,
                    },
                    intervalo,
                );
            } else {
                break;
            }
        }

        Ok(expressao)
    }

    fn atomo(&mut self) -> Result<Expressao, ErroAnalise> {
        let token = self.atual().clone();

        match token.tipo {
            TipoToken::Inteiro => {
                self.avancar();
                match token.literal {
                    Some(ValorLiteral::Inteiro(valor)) => {
                        Ok(Expressao::literal(Literal::Inteiro(valor), token.intervalo))
                    }
                    _ => Err(ErroAnalise::novo(
                        "Token inteiro sem valor literal valido.",
                        &token,
                    )),
                }
            }
            TipoToken::Decimal => {
                self.avancar();
                match token.literal {
                    Some(ValorLiteral::Decimal(valor)) => {
                        Ok(Expressao::literal(Literal::Decimal(valor), token.intervalo))
                    }
                    _ => Err(ErroAnalise::novo(
                        "Token decimal sem valor literal valido.",
                        &token,
                    )),
                }
            }
            TipoToken::Texto => {
                self.avancar();
                match token.literal {
                    Some(ValorLiteral::Texto(valor)) => {
                        Ok(Expressao::literal(Literal::Texto(valor), token.intervalo))
                    }
                    _ => Err(ErroAnalise::novo(
                        "Token de texto sem valor literal valido.",
                        &token,
                    )),
                }
            }
            TipoToken::Caractere => {
                self.avancar();
                match token.literal {
                    Some(ValorLiteral::Caractere(valor)) => Ok(Expressao::literal(
                        Literal::Caractere(valor),
                        token.intervalo,
                    )),
                    _ => Err(ErroAnalise::novo(
                        "Token de caractere sem valor literal valido.",
                        &token,
                    )),
                }
            }
            TipoToken::Identificador => {
                self.avancar();
                if self.eh("(") && self.proximo_inicia_construtor() {
                    self.construtor(token)
                } else {
                    Ok(Expressao::identificador(token.valor, token.intervalo))
                }
            }
            TipoToken::TipoLista => Err(ErroAnalise::novo(
                "Tipo de lista nao pode ser usado como expressao.",
                &token,
            )),
            TipoToken::PalavraReservada => match token.valor.as_str() {
                "verdadeiro" => {
                    self.avancar();
                    Ok(Expressao::literal(Literal::Booleano(true), token.intervalo))
                }
                "falso" => {
                    self.avancar();
                    Ok(Expressao::literal(
                        Literal::Booleano(false),
                        token.intervalo,
                    ))
                }
                "nulo" => {
                    self.avancar();
                    Ok(Expressao::literal(Literal::Nulo, token.intervalo))
                }
                "argumentos_cli" => {
                    self.avancar();
                    self.esperar("(")?;
                    self.esperar(")")?;
                    Ok(Expressao::nova(
                        ExpressaoTipo::ArgumentosCli,
                        self.intervalo_desde(token.intervalo.inicio),
                    ))
                }
                _ => Err(ErroAnalise::novo(
                    format!(
                        "Palavra reservada '{}' nao inicia uma expressao.",
                        token.valor
                    ),
                    &token,
                )),
            },
            TipoToken::Delimitador if token.valor == "[" => self.lista_ou_leitura(),
            TipoToken::Delimitador if token.valor == "(" => {
                self.avancar();
                let expressao = self.expressao()?;
                self.esperar(")")?;
                let intervalo = self.intervalo_desde(token.intervalo.inicio);
                Ok(Expressao::nova(
                    ExpressaoTipo::Agrupada(Box::new(expressao)),
                    intervalo,
                ))
            }
            _ => Err(ErroAnalise::novo(
                format!("Esperada expressao, encontrado '{}'.", token.valor),
                &token,
            )),
        }
    }

    fn proximo_inicia_construtor(&self) -> bool {
        self.tokens
            .get(self.indice + 1)
            .is_some_and(|token| token.tipo == TipoToken::Identificador)
            && self
                .tokens
                .get(self.indice + 2)
                .is_some_and(|token| token.valor == "=")
    }

    fn construtor(&mut self, nome: Token) -> Result<Expressao, ErroAnalise> {
        self.esperar("(")?;
        let mut campos = Vec::new();

        loop {
            let inicio_campo = self.atual().intervalo.inicio;
            let campo = self.esperar_identificador()?.valor;
            self.esperar("=")?;
            let valor = self.expressao()?;
            campos.push(ValorCampo {
                nome: campo,
                valor,
                intervalo: self.intervalo_desde(inicio_campo),
            });

            if !self.conferir(",") {
                break;
            }
            if self.eh(")") {
                break;
            }
        }

        self.esperar(")")?;
        Ok(Expressao::nova(
            ExpressaoTipo::ConstrutorEstrutura {
                nome: nome.valor,
                campos,
            },
            Intervalo::novo(nome.intervalo.inicio, self.anterior().intervalo.fim),
        ))
    }

    fn argumentos_ate_fechamento(&mut self) -> Result<Vec<Expressao>, ErroAnalise> {
        let mut argumentos = Vec::new();
        if self.eh(")") {
            return Ok(argumentos);
        }

        loop {
            argumentos.push(self.expressao()?);
            if !self.conferir(",") {
                break;
            }
        }
        Ok(argumentos)
    }

    fn lista_ou_leitura(&mut self) -> Result<Expressao, ErroAnalise> {
        let abertura = self.esperar("[")?;
        if self.conferir("leitura") {
            self.esperar("]")?;
            self.esperar("(")?;
            let caminho = self.expressao()?;
            self.esperar(")")?;
            return Ok(Expressao::nova(
                ExpressaoTipo::LeituraArquivo {
                    caminho: Box::new(caminho),
                },
                self.intervalo_desde(abertura.intervalo.inicio),
            ));
        }

        let mut itens = Vec::new();
        if !self.eh("]") {
            loop {
                itens.push(self.expressao()?);
                if !self.conferir(",") {
                    break;
                }
            }
        }
        self.esperar("]")?;
        Ok(Expressao::nova(
            ExpressaoTipo::Lista(itens),
            self.intervalo_desde(abertura.intervalo.inicio),
        ))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn parse(codigo: &str) -> Result<Programa, ErroAnalise> {
        analisar(codigo)
    }

    #[test]
    fn analisa_programa_vazio() {
        let programa = parse("").expect("programa vazio valido");
        assert!(programa.itens.is_empty());
    }

    #[test]
    fn analisa_declaracoes_tipos_e_modificadores() {
        let codigo = r#"
            publico global variavel contador: inteiro_i64 = 0;
            constante LIMITE: u32 = 100;
            variavel nomes: lista_texto = [];
            variavel matriz: lista_lista_i32 = [[1, 2], [3, 4]];
            publico estrutura Pessoa: {
                nome: texto,
                idade: i32;
            };
            publico sinonimo Estado: {
                Ativo,
                Inativo,
            };
            publico sin Situacao: {
                Aberta,
                Fechada
            };
        "#;
        let programa = parse(codigo).expect("declaracoes validas");
        assert_eq!(programa.itens.len(), 7);
        assert!(matches!(
            programa.itens[0],
            Item::Declaracao(Declaracao::Variavel(_))
        ));
        assert!(matches!(
            programa.itens[4],
            Item::Declaracao(Declaracao::Estrutura(_))
        ));
        assert!(matches!(
            programa.itens[5],
            Item::Declaracao(Declaracao::Enumeracao(_))
        ));
    }

    #[test]
    fn permite_declaracao_global_no_escopo_do_modulo() {
        let codigo = "modulo sistema: { publico global var contador: i32 = 0; };";
        assert!(parse(codigo).is_ok());
    }

    #[test]
    fn analisa_modulos_importacoes_e_funcoes() {
        let codigo = r#"
            modulo sistema: {
                importar bibliotecaTexto(converter);
                funcao somar(a: i32, b: inteiro_i32) -> i32: {
                    retornar a + b;
                };
            };
            funcao iniciar(): {
                exibir "Nebula";
            };
        "#;
        let programa = parse(codigo).expect("modulos e funcoes validos");
        assert_eq!(programa.itens.len(), 2);
    }

    #[test]
    fn respeita_precedencia_e_unarios_encadeados() {
        let programa = parse("variavel valor: i32 = -nao +2 * 3 + 4;").expect("expressao valida");
        let Item::Declaracao(Declaracao::Variavel(variavel)) = &programa.itens[0] else {
            panic!("variavel esperada");
        };
        assert!(matches!(
            variavel.inicializador.tipo,
            ExpressaoTipo::Binaria { .. }
        ));
    }

    #[test]
    fn analisa_atribuicoes_em_identificadores_membros_e_indices() {
        let programa = parse("pessoa.idade = 30; numeros[0] = 10;").expect("atribuicoes validas");
        assert_eq!(programa.itens.len(), 2);
        let Item::Instrucao(Instrucao::Atribuicao(atribuicao)) = &programa.itens[0] else {
            panic!("atribuicao esperada");
        };
        assert!(matches!(
            atribuicao.alvo.tipo,
            ExpressaoTipo::AcessoMembro { .. }
        ));
    }

    #[test]
    fn literais_nao_sao_confundidos_com_palavras_declarativas_ou_de_controle() {
        assert!(parse(r#"modulo sistema: { "var" nome: i32 = 1; };"#).is_err());
        assert!(parse(r#"funcao executar(): { enquanto (verdadeiro): { "parar" }; };"#).is_err());
    }

    #[test]
    fn literais_de_texto_com_nomes_reservados_nao_viram_operadores() {
        let codigo = r#"
            exibir "nao";
            exibir "e";
            exibir "ou";
            exibir "se";
            exibir "publico";
            variavel palavras: lista_texto = ["escrita", "leitura"];
        "#;
        assert!(parse(codigo).is_ok());
    }

    #[test]
    fn analisa_condicionais_lacos_e_controle_de_fluxo() {
        let codigo = r#"
            funcao executar(condicao: booleano): {
                se (condicao): {
                    exibir("sim");
                };
                senao: {
                    exibir "nao";
                };
                enquanto (verdadeiro): {
                    parar;
                };
                para (item em argumentos_cli()): {
                    continuar;
                };
            };
        "#;
        let programa = parse(codigo).expect("controle de fluxo valido");
        assert_eq!(programa.itens.len(), 1);
    }

    #[test]
    fn analisa_combinar_e_entrada_saida() {
        let codigo = r#"
            funcao executar(): {
                variavel conteudo: texto = [leitura]("dados.txt");
                [escrita]("saida.txt", conteudo);
                combinar estado: {
                    caso Estado.Ativo: {
                        exibir "ativo";
                    };
                    padrao: {
                        exibir "outro";
                    };
                };
            };
        "#;
        parse(codigo).expect("combinar e io validos");
    }

    #[test]
    fn rejeita_terminadores_incorretos() {
        for codigo in [
            "publico estrutura Pessoa: { idade: i32; }",
            "publico sinonimo Estado: { Ativo, Inativo, }",
            "se (verdadeiro): {}",
            "se (verdadeiro): {} senao: {}",

            "publico sin Estado: { Ativo, Inativo, };",
            "se (verdadeiro): {}",
            "funcao f(): {}",
        ] {
            assert!(parse(codigo).is_err(), "deveria rejeitar: {codigo}");
        }
    }

    #[test]
    fn exige_ponto_e_virgula_em_todas_as_instrucoes_simples() {
        let validos = [
            "var x: i32 = 1;",
            "x = 2;",
            "exibir(1);",
            "executar();",
            "retornar;",
            "funcao executar(): { enquanto (verdadeiro): { parar; }; };",
            "funcao executar(): { enquanto (verdadeiro): { continuar; }; };",
        ];
        for codigo in validos {
            assert!(parse(codigo).is_ok(), "deveria aceitar: {codigo}");
        }

        let invalidos = [
            "var x: i32 = 1",
            "x = 2",
            "exibir(1)",
            "executar()",
            "retornar",
            "funcao executar(): { enquanto (verdadeiro): { parar }; };",
            "funcao executar(): { enquanto (verdadeiro): { continuar }; };",
        ];
        for codigo in invalidos {
            assert!(parse(codigo).is_err(), "deveria rejeitar: {codigo}");
        }
    }

    #[test]
    fn exige_terminador_universal_em_declaracoes_e_blocos() {
        let validos = [
            "estrutura Pessoa: { idade: i32; };",
            "sinonimo Estado: { Ativo, Inativo, };",
            "sin Estado: { Ativo, Inativo };",
            "se (verdadeiro): {};",
            "se (verdadeiro): {}; senao: {};",
            "enquanto (falso): {};",
            "para (item em argumentos_cli()): {};",
            "combinar 1: {};",
            "modulo sistema: {};",
            "funcao executar(): {};",
        ];
        for codigo in validos {
            assert!(parse(codigo).is_ok(), "deveria aceitar: {codigo}");
        }

        let invalidos = [
            "estrutura Pessoa: { idade: i32; }",
            "sinonimo Estado: { Ativo, Inativo, }",
            "sin Estado: { Ativo, Inativo }",
            "se (verdadeiro): {}",
            "se (verdadeiro): {}; senao: {}",
            "se (verdadeiro): {} senao: {};",
            "enquanto (falso): {}",
            "funcao executar(): {}",
        ];
        for codigo in invalidos {
            assert!(parse(codigo).is_err(), "deveria rejeitar: {codigo}");
        }
    }

    #[test]
    fn rejeita_modificadores_e_controle_invalidos() {
        for codigo in [
            "global publico var x: i32 = 0;",
            "publico privado var x: i32 = 0;",
            "global funcao f(): {};",
            "parar;",
            "continuar;",
            "var x: lista_vazio = [];",
        ] {
            assert!(parse(codigo).is_err(), "deveria rejeitar: {codigo}");
        }
    }

    #[test]
    fn diferencia_chamadas_posicionais_de_construtores_nomeados() {
        assert!(parse("var p: Pessoa = Pessoa(nome = \"Ana\", idade = 20);").is_ok());
        assert!(parse("var p: Pessoa = Pessoa(\"Ana\", 20);").is_ok());
    }

    #[test]
    fn rejeita_chamadas_de_instrucoes_fora_da_producao_chamada() {
        assert!(parse("(executar)();").is_err());
        assert!(parse("[1]();").is_err());
        assert!(parse(r#"Pessoa(nome = "Ana").idade;"#).is_err());
        assert!(parse("executar().resultado;").is_ok());
    }

    #[test]
    fn respeita_separadores_estritos_e_combinacao_vazia_da_ebnf() {
        assert!(parse("combinar estado: {}; ").is_ok());
        assert!(parse("var valores: lista_i32 = [1,];").is_err());
        assert!(parse("estrutura Pessoa: { idade: i32,; }").is_err());
    }

    #[test]
    fn parser_completa_fluxo_de_tokens_sem_eof_explicito() {
        let mut tokens = Lexer::novo("var valor: i32 = 42;")
            .tokenizar()
            .expect("lexico valido");
        tokens.pop();
        let programa = Parser::novo(tokens)
            .analisar_programa()
            .expect("Parser deve completar EOF");
        assert_eq!(programa.itens.len(), 1);
    }

    #[test]
    fn diagnosticos_informam_linha_e_coluna() {
        let erro = parse("var x: i32 = ;").expect_err("expressao ausente");
        assert_eq!(erro.linha, 1);
        assert!(erro.coluna > 1);
        assert!(!erro.mensagem.is_empty());
    }
}
