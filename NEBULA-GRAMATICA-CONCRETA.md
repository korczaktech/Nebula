# Nebula — Gramática Concreta da Fase 1

**Linguagem:** Nebula (`.nbx`)  
**Status:** Gramática inicial para implementação do compilador  
**Base normativa:** `NEBULA-SINTAXE-FASE-1-RASCUNHO.md`

Este documento transforma as decisões registradas no caderno de sintaxe em regras que o Lexer e o Parser podem reconhecer. As formas alternativas registradas por Raphael são tratadas como formas válidas da mesma construção. Esta gramática não autoriza substituir essas formas por convenções de outras linguagens.

## 1. Convenções

A gramática usa EBNF:

- `A = B;` define uma regra.
- `|` indica alternativas.
- `[ ... ]` indica parte opcional.
- `{ ... }` indica repetição de zero ou mais ocorrências.
- Aspas simples representam símbolos literais da linguagem.
- Comentários iniciados por `//` ou delimitados por `/*` e `*/` não produzem tokens sintáticos.

Os nomes em maiúsculas, como `IDENTIFICADOR`, representam classes de tokens reconhecidas pelo Lexer.

## 2. Regras léxicas

### 2.1 Caracteres e espaços

A origem do arquivo é interpretada como texto Unicode UTF-8. Espaços, tabulações e quebras de linha separam tokens, mas não encerram instruções. O encerramento de uma instrução simples é sempre o token `;`.

Identificadores aceitam letras Unicode, números depois do primeiro caractere e sublinhado. O primeiro caractere deve ser uma letra ou sublinhado. São aceitos os estilos camelCase, PascalCase e snake_case.

```ebnf
LETRA          = letra Unicode ;
DIGITO         = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
IDENTIFICADOR  = (LETRA | "_"), { LETRA | DIGITO | "_" } ;
```

Palavras reservadas são reconhecidas sem diferenciar maiúsculas de minúsculas? **Não**: a comparação é sensível a maiúsculas e minúsculas. Assim, `variavel` é palavra reservada e `Variavel` é outro identificador. Os nomes definidos pelo programador preservam sua grafia.

### 2.2 Literais

```ebnf
INTEIRO        = DIGITO, { DIGITO | "_" } ;
DECIMAL        = DIGITO, { DIGITO | "_" }, ".", DIGITO, { DIGITO | "_" } ;
TEXTO          = '"', { CARACTERE_TEXTO | ESCAPE }, '"' ;
CARACTERE      = "'", (CARACTERE_TEXTO | ESCAPE), "'" ;
ESCAPE         = "\\", ("n" | "r" | "t" | '"' | "'" | "\\") ;
BOOLEANO       = "verdadeiro" | "falso" ;
NULO           = "nulo" ;
```

O escape `\\n` representa quebra de linha. Também são reconhecidos `\\r`, `\\t`, aspas e barra invertida escapadas. O tabulador não precisa ser usado para formatar o código.

### 2.3 Comentários

```ebnf
COMENTARIO_LINHA  = "//", { qualquer caractere exceto quebra de linha } ;
COMENTARIO_BLOCO  = "/*", { qualquer caractere até "*/" }, "*/" ;
```

Comentários são ignorados pelo Parser. Comentários de bloco não são aninháveis na primeira versão.

### 2.4 Operadores e pontuação

```ebnf
OPERADOR = "=" | "+" | "-" | "*" | "/" | "%" |
           "==" | "!=" | "<" | ">" | "<=" | ">=" ;
PONTUACAO = ";" | ":" | "," | "." | "(" | ")" | "[" | "]" |
            "{" | "}" | "->" ;
```

O Lexer deve reconhecer primeiro os símbolos compostos mais longos, como `==`, `!=`, `<=`, `>=` e `->`, antes dos símbolos unitários.

## 3. Tipos

```ebnf
TIPO = TIPO_INTEIRO | TIPO_DECIMAL | "booleano" | "caractere" | "car" |
       "texto" | "vazio" | "nulo" | TIPO_LISTA | IDENTIFICADOR ;

TIPO_INTEIRO = "i8" | "i16" | "i32" | "i64" |
               "u8" | "u16" | "u32" | "u64" |
               "inteiro_i8" | "inteiro_i16" | "inteiro_i32" | "inteiro_i64" |
               "inteiro_u8" | "inteiro_u16" | "inteiro_u32" | "inteiro_u64" ;

TIPO_DECIMAL = "d32" | "d64" ;
TIPO_LISTA = "lista_", (TIPO_INTEIRO | TIPO_DECIMAL | "texto" | "caractere" | "booleano" | IDENTIFICADOR) ;
```

As formas longas e abreviadas de inteiros representam o mesmo tipo subjacente. `car` e `caractere` são equivalentes. Os decimais usam `d32` e `d64`; não usar `f32` ou `f64` como grafia da Nebula. O tipo de lista segue a forma `lista_i32`, `lista_u32`, `lista_inteiro_u32` e equivalentes.

## 4. Declarações e modificadores

### 4.1 Visibilidade e armazenamento

```ebnf
VISIBILIDADE = "publico" | "pub" | "privado" | "priv" ;
ARMAZENAMENTO = "global" ;
```

Uma declaração sem modificador público é privada por padrão. `publico` e `pub` tornam pública a declaração seguinte. `privado` e `priv` explicitam a visibilidade privada. `global` identifica uma declaração global.

### 4.2 Variáveis e constantes

```ebnf
DECLARACAO_VARIAVEL = [VISIBILIDADE], [ARMAZENAMENTO],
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
global variavel contador: i64 = 0;
constante LIMITE: u32 = 100;
publico const NOME: texto = "Nebula";
global constante ATIVO: booleano = verdadeiro;
```

A gramática explicita o identificador entre o nome da declaração e o tipo. As formas abreviadas e por extenso continuam aceitas.

### 4.3 Módulos e importações

```ebnf
DECLARACAO_MODULO = [VISIBILIDADE], "modulo", IDENTIFICADOR, ":", BLOCO ;
IMPORTACAO = "importar", IDENTIFICADOR, "(", IDENTIFICADOR, ")", ";" ;
```

Uma importação nomeia a biblioteca ou módulo e, entre parênteses, o recurso importado:

```nebula
importar sistema(iniciar);
importar bibliotecaTexto(converter);
```

### 4.4 Estruturas e enumerações

```ebnf
DECLARACAO_ESTRUTURA = [VISIBILIDADE], "estrutura", IDENTIFICADOR, ":", "{",
                       CAMPO, { [","] CAMPO }, [";"], "}", ";" ;
CAMPO = IDENTIFICADOR, ":", TIPO ;

DECLARACAO_ENUM = [VISIBILIDADE], ("sinonimo" | "sin"), IDENTIFICADOR, ":",
                  "{", IDENTIFICADOR, { ",", IDENTIFICADOR }, [","], "}", ";" ;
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
```

`sinonimo` e `sin` são as formas registradas para declaração de enumeração. O tipo declarado pode ser usado como tipo de variável e seus valores podem ser acessados com ponto.

### 4.5 Funções

```ebnf
DECLARACAO_FUNCAO = [VISIBILIDADE], "funcao", IDENTIFICADOR, "(",
                    [LISTA_PARAMETROS], ")", [ "->", TIPO ], ":", BLOCO ;

LISTA_PARAMETROS = PARAMETRO, { ",", PARAMETRO } ;
PARAMETRO = IDENTIFICADOR, ":", TIPO ;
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

`retornar`, `retorne`, `volte` e `voltar` são formas aceitas para a instrução de retorno.

## 5. Blocos e instruções

### 5.1 Blocos

```ebnf
BLOCO = "{", { INSTRUCAO | DECLARACAO }, "}" ;
```

O bloco é aberto por `{` e fechado por `}`. Quando uma declaração de bloco é concluída como uma instrução externa, o fechamento recebe `;`, formando `};`. O bloco intermediário de `senao` é ligado diretamente ao bloco do `se`, sem ponto e vírgula entre os dois.

### 5.2 Instruções

```ebnf
INSTRUCAO = DECLARACAO_VARIAVEL
          | DECLARACAO_CONSTANTE
          | ATRIBUICAO
          | CHAMADA
          | INSTRUCAO_RETORNO
          | INSTRUCAO_EXIBIR
          | INSTRUCAO_LEITURA
          | INSTRUCAO_ESCRITA
          | INSTRUCAO_SE
          | INSTRUCAO_ENQUANTO
          | INSTRUCAO_PARA
          | INSTRUCAO_COMBINAR
          | INSTRUCAO_PARAR
          | INSTRUCAO_CONTINUAR
          | BLOCO ;

ATRIBUICAO = IDENTIFICADOR, "=", EXPRESSAO, ";" ;
INSTRUCAO_RETORNO = ("retornar" | "retorne" | "volte" | "voltar"), [EXPRESSAO], ";" ;
INSTRUCAO_PARAR = ("parar" | "pare"), ";" ;
INSTRUCAO_CONTINUAR = ("continuar" | "continue" | "continua" | "prossiga"), ";" ;
```

Toda instrução simples termina com ponto e vírgula. A quebra de linha não substitui o ponto e vírgula.

### 5.3 Condicionais e laços

```ebnf
INSTRUCAO_SE = "se", "(", EXPRESSAO, ")", ":", BLOCO,
               [ "senao", ":", BLOCO ], ";" ;

INSTRUCAO_ENQUANTO = "enquanto", "(", EXPRESSAO, ")", ":", BLOCO, ";" ;

INSTRUCAO_PARA = "para", "(", IDENTIFICADOR, "em", EXPRESSAO, ")", ":", BLOCO, ";" ;
```

Exemplos:

```nebula
se (idade >= 18): {
    exibir("Maior de idade");
}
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

`parar` e `continuar` só são válidos dentro de laços.

### 5.4 Combinação de casos

```ebnf
INSTRUCAO_COMBINAR = "combinar", EXPRESSAO, ":", "{",
                     { "caso", EXPRESSAO, ":", BLOCO, ";" },
                     [ "padrao", ":", BLOCO, ";" ],
                     "}", ";" ;
```

Cada alternativa começa com `caso`; `padrao` é opcional e representa a alternativa padrão.

## 6. Expressões

### 6.1 Átomos e chamadas

```ebnf
EXPRESSAO = EXPRESSAO_OU ;

EXPRESSAO_ATOMO = LITERAL
                | IDENTIFICADOR
                | CHAMADA
                | ACESSO_MEMBRO
                | ACESSO_INDICE
                | LISTA_LITERAL
                | CONSTRUTOR_ESTRUTURA
                | "(", EXPRESSAO, ")" ;

CHAMADA = IDENTIFICADOR, "(", [LISTA_ARGUMENTOS], ")" ;
LISTA_ARGUMENTOS = EXPRESSAO, { ",", EXPRESSAO } ;
ACESSO_MEMBRO = EXPRESSAO_ATOMO, ".", IDENTIFICADOR ;
ACESSO_INDICE = EXPRESSAO_ATOMO, "[", EXPRESSAO, "]" ;
LISTA_LITERAL = "[", [LISTA_ARGUMENTOS], "]" ;
```

A criação de estrutura usa o nome do tipo seguido dos campos nomeados entre parênteses:

```nebula
variavel pessoa: Pessoa = Pessoa(nome = "Ana", idade = 25);
exibir(pessoa.nome);
```

### 6.2 Precedência

Da maior para a menor precedência:

1. Chamadas, acesso a membros e índices.
2. Operador unário `nao`.
3. Multiplicação, divisão e módulo: `*`, `/`, `%`.
4. Adição e subtração: `+`, `-`.
5. Comparações relacionais: `<`, `>`, `<=`, `>=`.
6. Igualdade: `==`, `!=`.
7. Operador lógico `e`.
8. Operador lógico `ou`.

Operadores binários do mesmo nível associam da esquerda para a direita. Parênteses permitem agrupar expressões e alterar a ordem de avaliação.

```ebnf
EXPRESSAO_OU = EXPRESSAO_E, { "ou", EXPRESSAO_E } ;
EXPRESSAO_E = EXPRESSAO_IGUALDADE, { "e", EXPRESSAO_IGUALDADE } ;
EXPRESSAO_IGUALDADE = EXPRESSAO_RELACIONAL, { ("==" | "!="), EXPRESSAO_RELACIONAL } ;
EXPRESSAO_RELACIONAL = EXPRESSAO_ADITIVA, { ("<" | ">" | "<=" | ">="), EXPRESSAO_ADITIVA } ;
EXPRESSAO_ADITIVA = EXPRESSAO_MULTIPLICATIVA, { ("+" | "-"), EXPRESSAO_MULTIPLICATIVA } ;
EXPRESSAO_MULTIPLICATIVA = EXPRESSAO_UNARIA, { ("*" | "/" | "%"), EXPRESSAO_UNARIA } ;
EXPRESSAO_UNARIA = [ "nao" | "-" | "+" ], EXPRESSAO_POSFIXA ;
EXPRESSAO_POSFIXA = EXPRESSAO_ATOMO, { ("." IDENTIFICADOR) | ("[" EXPRESSAO "]") | ("(" [LISTA_ARGUMENTOS] ")") } ;
```

### 6.3 Literais

```ebnf
LITERAL = INTEIRO | DECIMAL | TEXTO | CARACTERE | BOOLEANO | NULO ;
```

## 7. Entrada e saída

```ebnf
INSTRUCAO_EXIBIR = ("exibir" | "mostrar" | "escrever" | "emitir" | "saida"),
                   ( "(", EXPRESSAO, ")" | EXPRESSAO ), ";" ;

INSTRUCAO_LEITURA = "variavel", IDENTIFICADOR, ":", "texto", "=",
                    "[", "leitura", "]", "(", TEXTO, ")", ";" ;

INSTRUCAO_ESCRITA = "[", "escrita", "]", "(", TEXTO, ",", EXPRESSAO, ")", ";" ;

ARGUMENTOS_CLI = "argumentos_cli", "(", ")" ;
```

Formas reconhecidas de exibição:

```nebula
exibir("Olá Mundo");
exibir(42);
exibir "Olá Mundo";
exibir 42;
```

As operações de arquivo preservam os nomes definidos no caderno: `[leitura](caminho)` e `[escrita](caminho, conteudo)`.

## 8. Programa e ordem de processamento

```ebnf
PROGRAMA = { IMPORTACAO | DECLARACAO_MODULO | DECLARACAO | INSTRUCAO } ;
DECLARACAO = DECLARACAO_VARIAVEL | DECLARACAO_CONSTANTE |
             DECLARACAO_ESTRUTURA | DECLARACAO_ENUM | DECLARACAO_FUNCAO ;
```

O compilador deve processar o arquivo em etapas:

1. Lexer: converte caracteres em tokens, mantendo linha e coluna.
2. Parser: reconhece declarações, blocos, instruções e expressões e constrói a AST.
3. Resolução de nomes: registra módulos, tipos, funções, variáveis e constantes antes de validar referências.
4. Análise semântica: verifica escopos, visibilidade, tipos, retornos e uso válido de laços.
5. Geração/execução: transforma a AST validada no formato de execução definido pelo backend.

A ordem textual das declarações não deve impedir a referência a uma função ou tipo declarado posteriormente no mesmo módulo. Variáveis locais, por outro lado, só podem ser usadas após sua declaração.

## 9. Regras semânticas mínimas

- Variáveis podem receber novas atribuições; constantes não.
- Uma variável ou constante tem o tipo declarado após `: `.
- O valor inicial deve ser compatível com o tipo declarado.
- `verdadeiro` e `falso` são valores booleanos.
- `nulo` representa ausência de valor e não é automaticamente compatível com qualquer tipo; regras de opcionais pertencem à fase posterior.
- `retornar` encerra a execução da função atual e seu valor deve corresponder ao tipo declarado após `->`.
- Uma função declarada com retorno `vazio` não retorna valor.
- `parar` e `continuar` exigem um laço envolvente.
- Condições de `se` e `enquanto` devem resultar em booleano.
- O acesso a índice deve usar um inteiro não negativo e respeitar os limites em tempo de execução.
- Campos de estrutura e valores de enum devem existir na declaração do tipo.

## 10. Pontos de implementação e compatibilidade

As seguintes decisões foram inferidas para tornar a gramática implementável, sem alterar a sintaxe expressamente definida:

1. Os exemplos esquemáticos `pub var: tipo = valor` e `global var: tipo = valor` representam declarações completas com um identificador entre a palavra de declaração e os dois-pontos.
2. `pub` é tratado como abreviação de `publico`; `priv` como abreviação de `privado`.
3. `sinonimo` e `sin` são os introdutores de enumeração definidos no caderno.
4. Os campos de estrutura aceitam vírgula entre campos e ponto e vírgula no último campo, conforme o exemplo normativo.
5. O bloco do `senao` liga-se ao `se` sem um terminador intermediário; o terminador `;` aparece depois do bloco condicional completo.
6. `exibir` aceita as duas formas de chamada documentadas, com e sem parênteses.
7. As operações de arquivo usam os identificadores entre colchetes `[leitura]` e `[escrita]`, conforme as definições preenchidas.

### Itens que exigem validação antes de congelar a gramática

- A forma de enumeração `sinonimo`/ `sin` substitui definitivamente `enumeracao`.
- A declaração de leitura foi registrada como inicialização de variável de texto; a gramática aqui mantém esse formato.
- O caderno cita `argumentos_cli`, mas não especifica uma forma alternativa de atribuição; a chamada `argumentos_cli()` é mantida.
- A compatibilidade de `nulo` com tipos concretos precisa permanecer restrita até a definição do tipo opcional na fase 3.
- A sintaxe de funções com retorno vazio pode usar `-> vazio` ou omitir a seta; ambas as formas são aceitas pelo Parser inicial se o retorno for inferido como vazio quando omitido.

## 11. Critério de conformidade

Uma implementação está em conformidade com esta gramática quando:

- reconhece as formas por extenso e abreviadas documentadas;
- respeita os modificadores de visibilidade e o escopo global;
- reconhece `;` como encerramento de instruções simples;
- reconhece blocos com chaves e o encadeamento de `se`/ `senao`;
- constrói expressões com a precedência especificada;
- rejeita sintaxe malformada com diagnóstico de linha e coluna;
- não transforma silenciosamente uma forma inválida em outra construção.

Esta gramática é a base do Parser da Fase 1. Se uma regra do caderno de sintaxe for posteriormente alterada por Raphael, esta gramática e os testes do Parser devem ser atualizados para refletir a decisão.
