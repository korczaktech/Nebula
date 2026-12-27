# Nebula — Gramática Concreta

**Linguagem:** Nebula (`.nbx`)  
**Status:** Gramática normativa da Fase 1 e dos recursos de orientação a objetos da Fase 3 Etapa 1  
**Base normativa:** `NEBULA-SINTAXE-FASE-1-RASCUNHO.md` e decisões de implementação da Fase 3 Etapa 1

Este documento transforma as decisões registradas no caderno de sintaxe em regras formais que o Lexer e o Parser podem reconhecer sem ambiguidades. As formas alternativas registradas por Raphael são tratadas como formas válidas da mesma construção.

## 1. Convenções

A gramática usa EBNF:

- `A = B;` define uma regra.
- `|` indica alternativas.
- `[ ... ]` indica parte opcional.
- `{ ... }` indica repetição de zero ou mais ocorrências.
- Aspas duplas representam símbolos literais da linguagem.
- Comentários iniciados por `//` ou delimitados por `/*` e `*/` não produzem tokens sintáticos.

Os nomes em maiúsculas, como `IDENTIFICADOR`, representam classes de tokens reconhecidas pelo Lexer.

## 2. Regras léxicas

### 2.1 Caracteres e espaços

A origem do arquivo é interpretada como texto Unicode UTF-8. Espaços, tabulações (`\t`) e quebras de linha (`\n`, `\r\n`, `\r`) separam tokens, mas não encerram instruções. O encerramento de instruções simples e declarações de bloco que exigem terminador é sempre o token `;`.

Identificadores aceitam letras Unicode, dígitos ASCII depois do primeiro caractere e sublinhado. O primeiro caractere deve ser uma letra Unicode ou sublinhado. São aceitos os estilos camelCase, PascalCase e snake_case.

```ebnf
LETRA          = letra Unicode ;
DIGITO         = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
IDENTIFICADOR  = (LETRA | "_"), { LETRA | DIGITO | "_" } ;
```

A comparação de palavras reservadas é sensível a maiúsculas e minúsculas (*case-sensitive*). Assim, `variavel` é palavra reservada e `Variavel` é um identificador comum. Os nomes definidos pelo programador preservam sua grafia.

### 2.2 Literais numéricos, de texto e de caractere

Sublinhados (`_`) em números são permitidos **apenas entre dígitos** (nunca no início, no fim, consecutivos como `1__2` ou adjacentes ao ponto decimal como `1_.0` ou `1._0`).

```ebnf
GRUPO_DIGITOS  = DIGITO, { ["_"], DIGITO } ;
INTEIRO        = GRUPO_DIGITOS ;
DECIMAL        = GRUPO_DIGITOS, ".", GRUPO_DIGITOS ;

TEXTO          = '"', { CARACTERE_TEXTO | ESCAPE }, '"' ;
CARACTERE      = "'", (CARACTERE_CAR | ESCAPE), "'" ;

CARACTERE_TEXTO = qualquer caractere Unicode exceto '"', "\" e quebras de linha ("\n", "\r") ;
CARACTERE_CAR   = qualquer caractere Unicode exceto "'", "\" e quebras de linha ("\n", "\r") ;

ESCAPE         = "\", ("n" | "r" | "t" | '"' | "'" | "\") ;
BOOLEANO       = "verdadeiro" | "falso" ;
NULO           = "nulo" ;
```

- **Proibições diretas em literais:** aspas do próprio delimitador (`"` em texto, `'` em caractere), barra invertida isolada (`\`) e quebras de linha literais (`\n`, `\r`) são proibidas sem escape; se ocorrerem ou se o arquivo terminar antes do fechamento, o Lexer deve emitir erro léxico com linha e coluna.
- **Literais de caractere (`'...'`):** devem conter exatamente 1 valor escalar Unicode ou 1 sequência de escape válida; literais vazios (`''`) ou com múltiplos caracteres (`'ab'`) geram erro léxico.

### 2.3 Comentários

```ebnf
COMENTARIO_LINHA  = "//", { qualquer caractere exceto "\n" e "\r" } ;
COMENTARIO_BLOCO  = "/*", { qualquer caractere exceto "*/" }, "*/" ;
```

- **Comentários de linha (`//`):** estendem-se até o próximo `\n`, `\r` ou fim de arquivo (`EOF`), sem consumir a quebra de linha como erro.
- **Comentários de bloco (`/* ... */`):** podem atravessar múltiplas linhas (consumindo `\n` e `\r` e incrementando o contador de linhas do Lexer) e **não são aninháveis** (o primeiro `*/` encontrado encerra o comentário).
- **Comentário de bloco não fechado:** se o arquivo atingir `EOF` antes de encontrar `*/`, o Lexer deve reportar erro léxico indicando a linha e a coluna de abertura do `/*`.

### 2.4 Operadores e pontuação

```ebnf
OPERADOR = "=" | "+" | "-" | "*" | "/" | "%" |
           "==" | "!=" | "<" | ">" | "<=" | ">=" ;

PONTUACAO = ";" | ":" | "," | "." | "(" | ")" | "[" | "]" |
            "{" | "}" | "->" ;
```

O Lexer deve reconhecer primeiro os delimitadores de comentário (`//`, `/*`) e os símbolos compostos mais longos (`==`, `!=`, `<=`, `>=`, `->`) antes dos símbolos unitários.

### 2.5 Palavras reservadas

O Lexer deve reservar as seguintes palavras-chave (não podem ser usadas como `IDENTIFICADOR`):

- **Declarações e visibilidade:** `variavel`, `var`, `constante`, `const`, `global`, `publico`, `pub`, `privado`, `priv`, `modulo`, `importar`, `estrutura`, `interface`, `implementar`, `novo`, `proprio`, `sinonimo`, `sin`, `funcao`
- **Tipos primitivos:** `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `inteiro_i8`, `inteiro_i16`, `inteiro_i32`, `inteiro_i64`, `inteiro_u8`, `inteiro_u16`, `inteiro_u32`, `inteiro_u64`, `d32`, `d64`, `booleano`, `caractere`, `car`, `texto`, `vazio`, `nulo`
- **Controle de fluxo e retorno:** `se`, `senao`, `enquanto`, `para`, `em`, `parar`, `pare`, `continuar`, `continue`, `continua`, `prossiga`, `combinar`, `caso`, `padrao`, `retornar`, `retorne`, `volte`, `voltar`
- **Operadores lógicos e literais:** `e`, `ou`, `nao`, `verdadeiro`, `falso`
- **Entrada e saída nativas:** `exibir`, `mostrar`, `escrever`, `emitir`, `saida`, `leitura`, `escrita`, `argumentos_cli`
- **Tipos de coleção:** `lista` (palavra reservada exata; tipos concretos usam o prefixo `lista_`).

A palavra `classe` é contextual: o Lexer a mantém como identificador para preservar o uso histórico do nome de campo `classe`, e o Parser a reconhece como introdutor de declaração quando aparece no início de um item. Assim, `classe Nome: { ... };` declara uma classe, enquanto `valor.classe` continua sendo acesso ao campo.

### 2.6 Reconhecimento lexical de tipos de lista (`lista_`)

O Lexer lê qualquer sequência contínua de letras Unicode, dígitos ASCII e `_` como um único token de palavra. Em seguida, classifica o lexema na seguinte ordem de prioridade:

1. **Palavras reservadas exatas** da seção 2.5.
2. **Tipo de lista (`TipoToken::TipoLista` / `TOKEN_TIPO_LISTA`):** todo lexema iniciado por `lista_` cujo sufixo seja um identificador válido. O token preserva o lexema completo (por exemplo, `lista_i32`, `lista_texto`, `lista_lista_i32`); a validação do tipo contido no sufixo é feita pelo Parser/resolvedor de tipos.
3. **`IDENTIFICADOR`:** qualquer outra palavra válida.

O prefixo `lista_` é reservado à sintaxe de tipos de lista e não pode iniciar nomes de variáveis, funções ou estruturas. O lexema isolado `lista_` e formas como `lista_1` geram erro léxico. A palavra exata `lista` é reservada, mas não constitui, sozinha, um tipo concreto.

## 3. Tipos

```ebnf
TIPO = TIPO_INTEIRO | TIPO_DECIMAL | "booleano" | "caractere" | "car" |
       "texto" | "vazio" | "nulo" | TOKEN_TIPO_LISTA |
       TIPO_RESULTADO | TIPO_OPCIONAL | IDENTIFICADOR ;

TIPO_INTEIRO = "i8" | "i16" | "i32" | "i64" |
               "u8" | "u16" | "u32" | "u64" |
               "inteiro_i8" | "inteiro_i16" | "inteiro_i32" | "inteiro_i64" |
               "inteiro_u8" | "inteiro_u16" | "inteiro_u32" | "inteiro_u64" ;

TIPO_DECIMAL = "d32" | "d64" ;

TOKEN_TIPO_LISTA = lexema único formado por "lista_" seguido de TIPO_ELEMENTO_LISTA ;
TIPO_LISTA        = TOKEN_TIPO_LISTA ;
(* O Lexer preserva o lexema completo em um único token. O Parser interpreta
   recursivamente o sufixo para construir TIPO_LISTA e listas aninhadas. *)
TIPO_ELEMENTO_LISTA = TIPO_INTEIRO | TIPO_DECIMAL | "texto" | "caractere" |
                      "car" | "booleano" | TIPO_LISTA | IDENTIFICADOR ;
```

As formas longas e abreviadas de inteiros representam o mesmo tipo subjacente. `car` e `caractere` são equivalentes. Os decimais usam `d32` e `d64`. O tipo de lista aceita tipos primitivos, estruturas/enums e listas aninhadas (ex.: `lista_i32`, `lista_car`, `lista_lista_i32`).

## 4. Declarações e modificadores

### 4.1 Visibilidade, armazenamento e ordem de modificadores

```ebnf
VISIBILIDADE  = "publico" | "pub" | "privado" | "priv" ;
ARMAZENAMENTO = "global" ;
MODIFICADORES_GLOBAL = [VISIBILIDADE], [ARMAZENAMENTO] ;
```

Regras normativas de combinação e ordem:

1. **Ordem obrigatória:** quando ambos estiverem presentes, `VISIBILIDADE` deve vir **sempre antes** de `ARMAZENAMENTO` (ex.: `publico global var x: i32 = 0;` é válido; `global publico var x: i32 = 0;` é erro de sintaxe).
2. **Unicidade de visibilidade:** é permitido no máximo **um** modificador de visibilidade por declaração. Combinações duplicadas ou contraditórias (como `publico privado`, `pub priv`, `publico pub`) são proibidas e geram erro de sintaxe.
3. **Escopo de `global`:** o modificador `global` é válido apenas em `DECLARACAO_VARIAVEL` e `DECLARACAO_CONSTANTE` no nível de módulo/programa (nunca dentro de funções ou blocos locais, nem em `funcao`, `estrutura`, `sinonimo` ou `modulo`).
4. **Padrão:** toda declaração sem modificador de visibilidade é privada por padrão.

### 4.2 Variáveis e constantes

```ebnf
DECLARACAO_VARIAVEL  = [VISIBILIDADE], [ARMAZENAMENTO],
                       ("variavel" | "var"), IDENTIFICADOR, ":", TIPO,
                       "=", EXPRESSAO, ";" ;

DECLARACAO_CONSTANTE = [VISIBILIDADE], [ARMAZENAMENTO],
                       ("constante" | "const"), IDENTIFICADOR, ":", TIPO,
                       "=", EXPRESSAO, ";" ;
```

Exemplos válidos:

```nebula
variavel nome: texto = "Nebula";
var idade: inteiro_u32 = 20;
publico var versao: texto = "2.0";
publico global variavel contador: i64 = 0;
constante LIMITE: u32 = 100;
publico const NOME: texto = "Nebula";
global constante ATIVO: booleano = verdadeiro;
```

### 4.3 Módulos e importações

```ebnf
DECLARACAO_MODULO = [VISIBILIDADE], "modulo", IDENTIFICADOR, ":", BLOCO_MODULO, ";" ;
BLOCO_MODULO      = "{", { IMPORTACAO | DECLARACAO }, "}" ;
IMPORTACAO        = "importar", IDENTIFICADOR, "(", IDENTIFICADOR, ")", ";" ;
```

Uma importação nomeia a biblioteca ou módulo e, entre parênteses, o recurso importado:

```nebula
importar sistema(iniciar);
importar bibliotecaTexto(converter);
```

**Resolução de módulos externos no compilador V0:**

A declaração `importar biblioteca(recurso);` resolve um arquivo relativo ao diretório do arquivo que contém a importação. O carregador procura, nesta ordem:

1. `biblioteca.nbx`;
2. `biblioteca/main.nbx`;
3. `biblioteca/mod.nbx`;
4. `biblioteca/biblioteca.nbx`.

O arquivo carregado forma o módulo identificado por `biblioteca`. Somente declarações marcadas como `publico` podem ser importadas por outro arquivo. Declarações privadas continuam acessíveis dentro do próprio módulo. Importações podem ser transitivas; ciclos, arquivos ausentes e recursos não exportados são erros. Os caminhos são relativos ao arquivo importador, não ao diretório de execução do processo.

Exemplo de projeto:

```text
projeto/
├── main.nbx
└── token.nbx
```

`main.nbx`:

```nebula
importar token(gerar);

funcao principal() -> vazio: {
    gerar();
};
```

`token.nbx`:

```nebula
publico funcao gerar() -> vazio: {
    exibir("Token carregado");
};
```

Os comandos `nebula parse`, `nebula check` e `nebula run` carregam o grafo de módulos a partir do arquivo informado. O comando `nebula tokens` continua analisando somente o arquivo indicado.

### 4.4 Estruturas e enumerações

```ebnf
DECLARACAO_ESTRUTURA = [VISIBILIDADE], "estrutura", IDENTIFICADOR, ":", "{",
                       CAMPO, { ",", CAMPO }, ";", "}", ";" ;
CAMPO                = IDENTIFICADOR, ":", TIPO ;

DECLARACAO_CLASSE = [VISIBILIDADE], "classe", IDENTIFICADOR, ":", "{",
                     { CAMPO | METODO_CLASSE }, "}", ";" ;
METODO_CLASSE = "funcao", IDENTIFICADOR, "(", [LISTA_PARAMETROS], ")",
                [ "->", TIPO ], ":", BLOCO, ";" ;
DECLARACAO_INTERFACE = [VISIBILIDADE], "interface", IDENTIFICADOR, ":", "{",
                        { ASSINATURA_INTERFACE }, "}", ";" ;
ASSINATURA_INTERFACE = "funcao", IDENTIFICADOR, "(", [LISTA_PARAMETROS], ")",
                        [ "->", TIPO ], ";" ;
DECLARACAO_IMPLEMENTACAO = "implementar", IDENTIFICADOR, "para", IDENTIFICADOR, ";" ;

DECLARACAO_ENUM      = DECLARACAO_ENUM_SINONIMO | DECLARACAO_ENUM_SIN ;
DECLARACAO_ENUM_SINONIMO = [VISIBILIDADE], "sinonimo", IDENTIFICADOR, ":",
                           "{", IDENTIFICADOR, { ",", IDENTIFICADOR }, ",", "}", ";" ;
DECLARACAO_ENUM_SIN   = [VISIBILIDADE], "sin", IDENTIFICADOR, ":",
                        "{", IDENTIFICADOR, { ",", IDENTIFICADOR }, "}", ";" ;
```

Exemplos:

```nebula
publico estrutura Pessoa: {
    nome: texto,
    idade: i32;
};

publico sinonimo Estado: {
    Ativo,
    Inativo,
    Encerrado,
};

publico sin Situacao: {
    Ativa,
    Inativa,
    Encerrada
};
```

- **Terminador de `estrutura`:** encerra-se obrigatoriamente com `};`.
- **Separadores de campos:** campos consecutivos devem ser separados por `,` e o último campo deve terminar obrigatoriamente com `;` antes de `}`.
- **Terminadores de enumeração:** tanto `sinonimo` quanto `sin` encerram-se obrigatoriamente com `};`.
- O tipo declarado pode ser usado como tipo de variável e seus valores podem ser acessados com ponto (`Estado.Ativo`).

### 4.5 Funções

```ebnf
DECLARACAO_FUNCAO = [VISIBILIDADE], "funcao", IDENTIFICADOR, "(",
                    [LISTA_PARAMETROS], ")", [ "->", TIPO ], ":", BLOCO, ";" ;

LISTA_PARAMETROS  = PARAMETRO, { ",", PARAMETRO } ;
PARAMETRO         = IDENTIFICADOR, ":", TIPO ;
```

Exemplos:

```nebula
funcao iniciar(): {
    exibir("Iniciado");
};

funcao somar(a: i32, b: inteiro_i32) -> i32: {
    retornar a + b;
};
```

Se `-> TIPO` for omitido na assinatura, o retorno da função é inferido como `vazio`.

### 4.6 Classes, métodos e interfaces — Fase 3 Etapa 1

A classe declara campos e métodos no mesmo corpo. Campos usam vírgula ou ponto e vírgula como separadores; um ponto e vírgula deve encerrar o campo antes de iniciar um método. Métodos são funções com um parâmetro implícito chamado `proprio`, que representa uma referência mutável à instância.

```nebula
classe Pessoa: {
    nome: texto;
    idade: i32;

    funcao aniversario(): {
        proprio.idade = proprio.idade + 1;
    };

    funcao apresentar() -> texto: {
        retornar proprio.nome;
    };
};
```

A criação de uma instância de classe usa `novo` e exige que todos os campos sejam inicializados exatamente uma vez:

```nebula
variavel pessoa: Pessoa = novo Pessoa(nome = "Ana", idade = 25);
pessoa.aniversario();
```

Interfaces declaram assinaturas sem corpos. A declaração `implementar Interface para Classe;` exige que a classe possua todos os métodos requeridos, com os mesmos tipos de parâmetros e retorno:

```nebula
interface Identificavel: {
    funcao id() -> i32;
};

classe Usuario: {
    codigo: i32;
    funcao id() -> i32: {
        retornar proprio.codigo;
    };
};

implementar Identificavel para Usuario;
```

Regras semânticas:

- `proprio` só existe dentro de métodos de classe e é implicitamente recebido por referência mutável.
- Métodos são chamados pelo membro da instância (`objeto.metodo(...)`).
- `novo` só constrói classes; estruturas continuam usando o construtor `Tipo(campo = valor)`.
- Cada classe deve ter nomes únicos de campos e métodos.
- Cada campo de classe deve ser informado exatamente uma vez no construtor.
- Uma classe que declara `implementar` deve cumprir todas as assinaturas da interface.
- O despacho de métodos é estático, resolvido pelo tipo concreto do receptor. Ainda não há valores de interface de primeira classe, objetos de trait, herança ou tabelas virtuais.
- Métodos genéricos ainda não são suportados.
- No interpretador, `proprio` é simulado com atualização do objeto receptor após a chamada. No backend C11, a instância é passada por ponteiro.

## 5. Blocos e instruções

### 5.1 Blocos

```ebnf
BLOCO = "{", { INSTRUCAO }, "}" ;
```

- O bloco é aberto por `{` e fechado por `}`.
- **Terminadores de bloco:** módulos, funções, a forma `sin` de enumeração, laços `enquanto`/ `para`, `combinar` e blocos isolados encerram-se com `};`.
- **Regra universal:** toda declaração e toda instrução composta que termina em bloco exige `};` após sua chave de fechamento. Isso inclui módulos, funções, estruturas, enumerações (`sinonimo` e `sin`), condicionais (`se` e o ramo `senao`), laços, `combinar` e blocos isolados.
- Em uma condicional com alternativa, o ramo `se` termina com `};` antes de `senao`, e o ramo `senao` também termina com `};`.

### 5.2 Instruções

```ebnf
INSTRUCAO = DECLARACAO_VARIAVEL_LOCAL
          | DECLARACAO_CONSTANTE_LOCAL
          | ATRIBUICAO
          | INSTRUCAO_CHAMADA
          | INSTRUCAO_RETORNO
          | INSTRUCAO_EXIBIR
          | INSTRUCAO_ESCRITA
          | INSTRUCAO_SE
          | INSTRUCAO_ENQUANTO
          | INSTRUCAO_PARA
          | INSTRUCAO_COMBINAR
          | INSTRUCAO_PARAR
          | INSTRUCAO_CONTINUAR
          | BLOCO, ";" ;

DECLARACAO_VARIAVEL_LOCAL  = ("variavel" | "var"), IDENTIFICADOR, ":", TIPO,
                             "=", EXPRESSAO, ";" ;
DECLARACAO_CONSTANTE_LOCAL = ("constante" | "const"), IDENTIFICADOR, ":", TIPO,
                             "=", EXPRESSAO, ";" ;

ATRIBUICAO          = ALVO_ATRIBUICAO, "=", EXPRESSAO, ";" ;
ALVO_ATRIBUICAO     = IDENTIFICADOR, { (".", IDENTIFICADOR) | ("[", EXPRESSAO, "]") } ;
INSTRUCAO_CHAMADA   = (CHAMADA | CONSTRUTOR_ESTRUTURA), ";" ;
CHAMADA             = IDENTIFICADOR,
                      { (".", IDENTIFICADOR) | ("[", EXPRESSAO, "]") },
                      "(", [LISTA_ARGUMENTOS], ")",
                      { (".", IDENTIFICADOR) | ("[", EXPRESSAO, "]") |
                        ("(", [LISTA_ARGUMENTOS], ")") } ;
INSTRUCAO_RETORNO   = ("retornar" | "retorne" | "volte" | "voltar"), [EXPRESSAO], ";" ;
INSTRUCAO_PARAR     = ("parar" | "pare"), ";" ;
INSTRUCAO_CONTINUAR = ("continuar" | "continue" | "continua" | "prossiga"), ";" ;
```

Toda instrução simples, inclusive `parar` e `pare`, termina obrigatoriamente com ponto e vírgula. A quebra de linha não substitui o ponto e vírgula.

### 5.3 Condicionais e laços

```ebnf
INSTRUCAO_SE       = "se", "(", EXPRESSAO, ")", ":", BLOCO, ";",
                      [ "senao", ":", BLOCO, ";" ] ;

INSTRUCAO_ENQUANTO = "enquanto", "(", EXPRESSAO, ")", ":", BLOCO, ";" ;

INSTRUCAO_PARA     = "para", "(", IDENTIFICADOR, "em", EXPRESSAO, ")", ":", BLOCO, ";" ;
```

Exemplos:

```nebula
se (idade >= 18): {
    exibir("Maior de idade");
};
senao: {
    exibir("Menor de idade");
};

enquanto (contador < 10): {
    contador = contador + 1;
};

para (numero em numeros): {
    exibir(numero);
};
```

- Tanto o bloco de `se` quanto o bloco de `senao` exigem `};` individualmente.
- `parar`, `pare`, `continuar`, `continue`, `continua` e `prossiga` são instruções simples e recebem `;`.
- `parar` (ou `pare`) e as formas de `continuar` só são válidos dentro de laços.

### 5.4 Combinação de casos

```ebnf
INSTRUCAO_COMBINAR = "combinar", EXPRESSAO, ":", "{",
                     { "caso", EXPRESSAO, ":", BLOCO, ";" },
                     [ "padrao", ":", BLOCO, ";" ],
                     "}", ";" ;
```

Cada alternativa começa com `caso`; `padrao` é opcional e representa a alternativa padrão.

## 6. Expressões

### 6.1 Átomos, construtores e chamadas

```ebnf
EXPRESSAO = EXPRESSAO_OU ;

EXPRESSAO_ATOMO = LITERAL
                | CONSTRUTOR_ESTRUTURA
                | CONSTRUTOR_CLASSE
                | "proprio"
                | IDENTIFICADOR
                | LISTA_LITERAL
                | EXPRESSAO_LEITURA
                | ARGUMENTOS_CLI
                | "(", EXPRESSAO, ")" ;

CONSTRUTOR_ESTRUTURA = IDENTIFICADOR, "(", LISTA_CAMPO_VALOR, ")" ;
CONSTRUTOR_CLASSE = "novo", IDENTIFICADOR, "(", LISTA_CAMPO_VALOR, ")" ;
LISTA_CAMPO_VALOR    = CAMPO_VALOR, { ",", CAMPO_VALOR }, [","] ;
CAMPO_VALOR          = IDENTIFICADOR, "=", EXPRESSAO ;

LISTA_ARGUMENTOS     = EXPRESSAO, { ",", EXPRESSAO } ;
LISTA_LITERAL        = "[", [LISTA_ARGUMENTOS], "]" ;
```

*Nota para o Parser:* argumentos nomeados no formato `IDENTIFICADOR = EXPRESSAO` identificam um `CONSTRUTOR_ESTRUTURA`; argumentos posicionais identificam uma chamada de função. Como estruturas da Fase 1 exigem ao menos um campo, `IDENTIFICADOR()` é uma chamada sem argumentos. A regra `INSTRUCAO_CHAMADA` exige uma chamada ou um construtor; um identificador, literal, acesso a membro ou índice isolado não constitui uma instrução válida.

Exemplo:

```nebula
variavel pessoa: Pessoa = Pessoa(nome = "Ana", idade = 25);
exibir(pessoa.nome);
```

### 6.2 Precedência

Da maior para a menor precedência:

1. Chamadas, acesso a membros e índices: `()`, `.`, `[]`.
2. Operadores unários: `nao`, `-`, `+`.
3. Multiplicação, divisão e módulo: `*`, `/`, `%`.
4. Adição e subtração: `+`, `-`.
5. Comparações relacionais: `<`, `>`, `<=`, `>=`.
6. Igualdade: `==`, `!=`.
7. Operador lógico `e`.
8. Operador lógico `ou`.

Operadores binários do mesmo nível associam da esquerda para a direita. Parênteses permitem agrupar expressões e alterar a ordem de avaliação.

```ebnf
EXPRESSAO_OU             = EXPRESSAO_E, { "ou", EXPRESSAO_E } ;
EXPRESSAO_E              = EXPRESSAO_IGUALDADE, { "e", EXPRESSAO_IGUALDADE } ;
EXPRESSAO_IGUALDADE      = EXPRESSAO_RELACIONAL, { ("==" | "!="), EXPRESSAO_RELACIONAL } ;
EXPRESSAO_RELACIONAL     = EXPRESSAO_ADITIVA, { ("<" | ">" | "<=" | ">="), EXPRESSAO_ADITIVA } ;
EXPRESSAO_ADITIVA        = EXPRESSAO_MULTIPLICATIVA, { ("+" | "-"), EXPRESSAO_MULTIPLICATIVA } ;
EXPRESSAO_MULTIPLICATIVA = EXPRESSAO_UNARIA, { ("*" | "/" | "%"), EXPRESSAO_UNARIA } ;
EXPRESSAO_UNARIA         = ( "nao" | "-" | "+" ), EXPRESSAO_UNARIA
                          | EXPRESSAO_POSFIXA ;
EXPRESSAO_POSFIXA        = EXPRESSAO_ATOMO, { (".", IDENTIFICADOR) | ("[", EXPRESSAO, "]") | ("(", [LISTA_ARGUMENTOS], ")") } ;
```

### 6.3 Literais

```ebnf
LITERAL = INTEIRO | DECIMAL | TEXTO | CARACTERE | BOOLEANO | NULO ;
```

## 7. Entrada e saída

```ebnf
INSTRUCAO_EXIBIR  = ("exibir" | "mostrar" | "escrever" | "emitir" | "saida"),
                    EXPRESSAO, ";" ;

EXPRESSAO_LEITURA = "[", "leitura", "]", "(", EXPRESSAO, ")" ;

INSTRUCAO_ESCRITA = "[", "escrita", "]", "(", EXPRESSAO, ",", EXPRESSAO, ")", ";" ;

ARGUMENTOS_CLI    = "argumentos_cli", "(", ")" ;
```

Formas reconhecidas de exibição e arquivos:

```nebula
exibir("Olá Mundo");
exibir(42);
exibir "Olá Mundo";
exibir 42;

var conteudo: texto = [leitura]("dados.txt");
[escrita]("saida.txt", conteudo);
var args: lista_texto = argumentos_cli();
```

*Nota:* Como `"(" EXPRESSAO ")"` já faz parte de `EXPRESSAO_ATOMO`, a regra `INSTRUCAO_EXIBIR` aceita tanto `exibir("oi");` quanto `exibir "oi";` e `exibir (10 + 5) * 2;` sem ambiguidade.

## 8. Programa e ordem de processamento

```ebnf
PROGRAMA   = { IMPORTACAO | DECLARACAO_MODULO | DECLARACAO | INSTRUCAO } ;
DECLARACAO = DECLARACAO_VARIAVEL | DECLARACAO_CONSTANTE |
             DECLARACAO_ESTRUTURA | DECLARACAO_CLASSE | DECLARACAO_INTERFACE |
             DECLARACAO_IMPLEMENTACAO | DECLARACAO_ENUM | DECLARACAO_FUNCAO ;
```

O compilador deve processar o arquivo em etapas:

1. **Lexer:** converte caracteres em tokens, mantendo linha e coluna.
2. **Parser:** reconhece declarações, blocos, instruções e expressões e constrói a AST.
3. **Resolução de nomes:** registra módulos, tipos, funções, variáveis e constantes antes de validar referências.
4. **Análise semântica:** verifica escopos, visibilidade, tipos, retornos e uso válido de laços.
5. **Geração/execução:** transforma a AST validada no formato de execução definido pelo backend.

A ordem textual das declarações não deve impedir a referência a uma função ou tipo declarado posteriormente no mesmo módulo. Variáveis locais, por outro lado, só podem ser usadas após sua declaração.

## 9. Regras semânticas mínimas

- Variáveis podem receber novas atribuições; constantes não.
- Uma variável ou constante tem o tipo declarado após `:`.
- O valor inicial deve ser compatível com o tipo declarado.
- `verdadeiro` e `falso` são valores booleanos.
- `nulo` representa ausência de valor e não é automaticamente compatível com qualquer tipo; opcional<T> usa os construtores Algum(valor) e Nada().
- `retornar` (e seus sinônimos) encerra a execução da função atual e seu valor deve corresponder ao tipo declarado após `->`.
- Uma função declarada com retorno `vazio` (ou sem `->`) não retorna valor.
- `parar` e `continuar` (e seus sinônimos) exigem um laço envolvente.
- Condições de `se` e `enquanto` devem resultar em booleano.
- O acesso a índice deve usar um inteiro não negativo e respeitar os limites em tempo de execução.
- Campos de estrutura e valores de enum devem existir na declaração do tipo.

## 10. Pontos de implementação e compatibilidade

1. `pub` é tratado como abreviação de `publico`; `priv` como abreviação de `privado`.
2. `sinonimo` e `sin` são os introdutores de enumeração definidos no caderno.
3. Os campos de estrutura são separados por `,`; o último campo exige `;` antes de `}`, e toda declaração de estrutura exige também `;` após a chave de fechamento.
4. O bloco de `se` exige `};` antes de um eventual `senao`; o bloco de `senao` também exige `};`.
5. `exibir` (e seus sinônimos) aceita chamadas com ou sem parênteses por meio de `EXPRESSAO`.
6. `[leitura](caminho)` funciona como expressão que retorna `texto`, permitindo uso com `var`, `variavel`, `const` ou reatribuição.
7. A palavra `saida` é reservada e funciona como alias de `exibir`, conforme a lista definitiva do caderno normativo.

## 11. Critério de conformidade

Uma implementação está em conformidade com esta gramática quando:

- reconhece as formas por extenso e abreviadas documentadas, incluindo `saida` como alias reservado de exibição;
- respeita a ordem e exclusividade dos modificadores de visibilidade e escopo global;
- reconhece os terminadores específicos de `sinonimo`, `sin`, `se` com e sem `senao`, e `parar`;
- valida os limites léxicos de números com `_`, literais de texto/caractere, comentários de bloco não fechados e tokens de tipo `lista_`;
- constrói expressões com a precedência especificada sem recursão à esquerda;
- rejeita sintaxe malformada com diagnóstico de linha e coluna;
- não transforma silenciosamente uma forma inválida em outra construção.

Esta gramática é a base normativa do Parser para os recursos documentados da Fase 1 e da Fase 3 Etapa 1. Se uma regra do caderno de sintaxe for posteriormente alterada por Raphael, esta gramática e os testes do Parser devem ser atualizados para refletir a decisão.


## 12. Tratamento de erros e tipos resultado/opcional

```ebnf
TIPO_RESULTADO = "resultado", "<", TIPO, ",", TIPO, ">" ;
TIPO_OPCIONAL  = "opcional", "<", TIPO, ">" ;

INSTRUCAO_TENTAR = "tentar", ":", BLOCO, ";",
                   "capturar", "(", IDENTIFICADOR, ")", ":", BLOCO, ";" ;

INSTRUCAO_LANCAR = "lancar", EXPRESSAO, ";" ;

CONSTRUTOR_RESULTADO = ("Ok" | "Erro"), "(", EXPRESSAO, ")" ;
CONSTRUTOR_OPCIONAL  = "Algum", "(", EXPRESSAO, ")" | "Nada", "(", ")" ;
PROPAGACAO_RESULTADO = "propagar", "(", IDENTIFICADOR, ")" ;
CONVERSAO_ERRO = "converter_erro", "(", IDENTIFICADOR, ")" ;
```

Exemplo:

```nebula
funcao principal() -> i32: {
    variavel resposta: resultado<i32, texto> = Ok(42);
    variavel nome: opcional<texto> = Nada();

    tentar: {
        variavel valor: i32 = propagar(resposta);
        exibir(valor);
        lancar "erro controlado";
    };
    capturar (erro): {
        exibir(erro);
    };
    retornar 0;
};
```

Regras semânticas:

- lancar exige uma expressão do tipo texto.
- capturar só declara a variável indicada dentro do seu próprio bloco; ela não existe após o fechamento do bloco.
- resultado<T, E> exige exatamente dois tipos; opcional<T> exige um.
- Ok e Erro recebem exatamente um payload, validado contra T ou E.
- Algum recebe exatamente um payload compatível com T; Nada não recebe argumentos.
- propagar exige um identificador do tipo resultado<T, texto>. O sucesso fornece T; a variante Erro encaminha sua mensagem ao capturador mais próximo.
- converter_erro exige um identificador do tipo resultado<T, E> e produz resultado<T, texto>, preservando Ok e convertendo o payload de Erro para texto. E deve ser inteiro, decimal, booleano ou texto.
- Sem um capturador ativo, um erro não capturado encerra a execução nativa ou retorna falha no interpretador.
- O tratamento de erros, resultado e opcional requer runtime habilitado; não pode ser usado em código sem_runtime.
- No backend C11, payloads agregados de resultado/opcional têm limite inline de 256 bytes; exceder o limite gera erro de runtime.

