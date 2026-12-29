# Nebula — Caderno de Sintaxe da Fase 1

**Status:** Rascunho para definição da sintaxe  
**Linguagem:** Nebula (`.nbx`)  
**Objetivo:** reunir todas as construções necessárias à Fase 1 e reservar um espaço para Raphael definir a sintaxe normativa.

> **Importante:** os exemplos deste documento são apenas ilustrativos. Eles não definem a sintaxe oficial. A sintaxe oficial será aquela preenchida nas seções **Sintaxe definitiva**. Nenhuma implementação do Lexer ou Parser deve tratar os exemplos como regras antes da aprovação da especificação.

---

## 1. Declarações e escopo

### 1.1 Variáveis

Exemplo ilustrativo:

```nebula
variavel nome: texto = "Nebula"
variavel idade: i32 = 20
```

**Sintaxe definitiva:**

```nebula
variavel nome: texto = "valor";
variavel idade: inteiro_u32 = valor;
var nome: texto = "valor";
var idade: u32 = valor;
pub var: tipo = valor;
pub variavel: tipo = valor;
publico var: tipo = valor;
publico variavel: tipo = valor;
```

### 1.2 Constantes

Exemplo ilustrativo:

```nebula
constante VERSAO: texto = "1.0.0"
constante LIMITE: u32 = 100
```

**Sintaxe definitiva:**

```nebula
constante nome: tipo = valor(se texto, necessario aspas);
const nome: tipo = valor;
pub constante: tipo = valor;
pub const: tipo = valor;
publico constante: tipo = valor;
publico const: tipo = valor;
```

### 1.3 Variáveis globais

Exemplo ilustrativo:

```nebula
global contador: i64 = 0
```

**Sintaxe definitiva:**

```nebula
global var: tipo = valor;
global variavel: tipo = valor;
global const: tipo = valor;
global constante: tipo = valor;
```

### 1.4 Visibilidade pública

Exemplo ilustrativo:

```nebula
publico funcao iniciar(): {
};
```

**Sintaxe definitiva:**

```nebula
Qualquer tipo de palavra chave publica, inicia-se com publico no inicio.
```

### 1.5 Visibilidade privada

Exemplo ilustrativo:

```nebula
privado funcao auxiliar(): {
};
```

**Sintaxe definitiva:**

```nebula
qualquer palavra chave que nao tiver publico na frente, é declarada privada, para especificar:
privado palavra-chave;
priv palavra-chave;
```

### 1.6 Módulos

Exemplo ilustrativo:

```nebula
modulo sistema: {
    funcao iniciar(): {
        exibir("Sistema iniciado")
    };
};
```

**Sintaxe definitiva:**

```nebula
modulo nome: {
    funcao iniciar(): {
    exibir("")
    };
};
```

### 1.7 Importações

Exemplo ilustrativo:

```nebula
importar sistema
importar sistema::iniciar
```

**Sintaxe definitiva:**

```nebula
importar nomeDaBiblioteca(nomeDoRecurso);
importar nomeDoModulo(nomeDoRecurso);
```

---

## 2. Tipos básicos

A Fase 1 precisa representar os seguintes tipos. Os nomes abaixo são os nomes técnicos previstos; a forma como serão escritos na linguagem deve ser definida nas seções correspondentes.

### 2.1 Inteiros com sinal

Tipos previstos: `i8`, `i16`, `i32`, `i64`.

Exemplo ilustrativo:

```nebula
variavel idade: i32 = 20
```

**Sintaxe definitiva:**

```nebula
funcionará de forma comum. mas podendo ser por extenso(inteiro_i32) ou simplificado(i32). mantendo os dois como certo.
variavel idade: i32 = 20
variavel idade: inteiro_i32 = 20
funciona com abreviacoes como var, const, constante.
cabe publico, privado, e global.
```

### 2.2 Inteiros sem sinal

Tipos previstos: `u8`, `u16`, `u32`, `u64`.

Exemplo ilustrativo:

```nebula
variavel quantidade: u32 = 100
```

**Sintaxe definitiva:**

```nebula
mesma proposta dos com sinal.
variavel idade: u32 = 20
variavel idade: inteiro_u32 = 20
funciona com abreviacoes var, const, constante.
cabe para publico, global, privado, 
```

### 2.3 Decimais

Tipos previstos: `f32`, `f64`.

Exemplo ilustrativo:

```nebula
variavel preco: f64 = 19.90
```

**Sintaxe definitiva:**

```nebula
mantem a estrutura, cabe publico, privado, e global
mantem a estrutura var, variavel, const, constante.
nao se usa mais f, usa-se d:
var preco: d64 = 10.99;
```

### 2.4 Booleanos

Valores previstos: verdadeiro e falso. Nome técnico previsto: `booleano`.

Exemplo ilustrativo:

```nebula
variavel ativo: booleano = verdadeiro
variavel encerrado: booleano = falso
```

**Sintaxe definitiva:**

```nebula
mantem estrutura, cabe privado, publico e global.
mantem estrutura, cabe variavel, var, const e constante.
```

### 2.5 Caractere

Exemplo ilustrativo:

```nebula
variavel inicial: caractere = 'N'
```

**Sintaxe definitiva:**

```nebula
var inicial: caractere = 'N'
var inicial: car = 'n'
```

### 2.6 Texto

Exemplo ilustrativo:

```nebula
variavel mensagem: texto = "Olá, Nebula"
```

**Sintaxe definitiva:**

```nebula
mantem a estrutura ja definida como ilustrativa
```

### 2.7 Vazio

Representa ausência de valor de retorno.

Exemplo ilustrativo:

```nebula
funcao executar() -> vazio: {
    exibir("Executando");
};
```

**Sintaxe definitiva:**

```nebula
mantem a sintaxe definida como ilustrativa
```

### 2.8 Nulo

Representa ausência de um valor.

Exemplo ilustrativo:

```nebula
variavel valor: texto = nulo
```

**Sintaxe definitiva:**

```nebula
mantem a estrutura universal. e o nulo funciona normalmente. seu nome é "nulo"
```

---

## 3. Estruturas de dados

### 3.1 Listas e vetores

Exemplo ilustrativo:

```nebula
variavel numeros: lista<i32> = [10, 20, 30]
```

**Sintaxe definitiva:**

```nebula
variavel numeros: lista_i32 = []
variavel numeros: lista_u32 = []
variavel numeros: lista_inteiro_u32 = []
```

### 3.2 Acesso a elementos de listas e vetores

Exemplo ilustrativo:

```nebula
variavel primeiro: i32 = numeros[0]
```

**Sintaxe definitiva:**

```nebula
variavel primeiro: i32 = numeros[0]
```

### 3.3 Estruturas (struct)

Exemplo ilustrativo:

```nebula
publico estrutura Pessoa: {
    nome: texto
    idade: i32
};
```

**Sintaxe definitiva:**

```nebula
publico estrutura Pessoa: {
    nome: texto,
    idade: i32;
};
```

### 3.4 Criação e acesso a estruturas

Exemplo ilustrativo:

```nebula
variavel pessoa: Pessoa = Pessoa(
    nome = "Ana",
    idade = 25,
)
exibir(pessoa.nome)
```

**Sintaxe definitiva:**

```nebula
mantem a sintaxe de exemplo acima.
```

### 3.5 Enumerações (enum)

Exemplo ilustrativo:

```nebula
publico enumeracao Estado: {
    Ativo
    Inativo
    Encerrado
};
```

**Sintaxe definitiva:**

```nebula
publico sinonimo Estado: {
    Ativo,
    Inativo,
    Encerrado,
};
publico sin Estado: {
    Ativo,
    Inativo,
    Encerrado
};
```

### 3.6 Valores de enumeração

Exemplo ilustrativo:

```nebula
variavel estado: Estado = Estado.Ativo
```

**Sintaxe definitiva:**

```nebula
mantem como está na ilustração
```

---

## 4. Funções

### 4.1 Declaração de função

Exemplo ilustrativo:

```nebula
funcao iniciar(): {
    exibir("Iniciado")
};
```

**Sintaxe definitiva:**

```nebula
funcao iniciar(): {
    exibir("Iniciado");
};
```

### 4.2 Parâmetros

Exemplo ilustrativo:

```nebula
funcao somar(a: i32, b: i32): {
};
```

**Sintaxe definitiva:**

```nebula
mantem como esta acima
```

### 4.3 Tipo de retorno

Exemplo ilustrativo:

```nebula
funcao somar(a: i32, b: i32) -> i32: {
    retornar a + b
};
```

**Sintaxe definitiva:**

```nebula
retornar
retorne
voltar
volte
```

### 4.4 Retorno

Exemplo ilustrativo:

```nebula
retornar resultado
```

**Sintaxe definitiva:**

```nebula
retornar
retorne
volte
voltar
```

### 4.5 Chamada de função

Exemplo ilustrativo:

```nebula
variavel resultado: i32 = somar(10, 20)
```

**Sintaxe definitiva:**

```nebula
mantem como está acima
```

### 4.6 Função sem parâmetros e sem retorno

Exemplo ilustrativo:

```nebula
funcao mostrar(): {
    exibir("Nebula")
};
```

**Sintaxe definitiva:**

```nebula
mantem como está acima
```

---

## 5. Controle de fluxo

### 5.1 Condicional `se`

Exemplo ilustrativo:

```nebula
se idade >= 18: {
    exibir("Maior de idade")
};
```

**Sintaxe definitiva:**

```nebula
se (idade >= 18): {
    exibir("maior de idade");
};

```

### 5.2 Alternativa `senao`

Exemplo ilustrativo:

```nebula
se idade >= 18: {
    exibir("Maior de idade")
senao: {
    exibir("Menor de idade")
};
};
```

**Sintaxe definitiva:**

```nebula
se (idade >= 18): {
    exibir("maior de idade");
};
senao: {
    exibir("menor de idade");
};
```

### 5.3 Laço `enquanto`

Exemplo ilustrativo:

```nebula
enquanto contador < 10: {
    contador = contador + 1
};
```

**Sintaxe definitiva:**

```nebula
enquanto (contador < 10): {
    contador = contador + 1;
};
```

### 5.4 Laço `para`

Exemplo ilustrativo:

```nebula
para numero em numeros: {
    exibir(numero)
};
```

**Sintaxe definitiva:**

```nebula
para (numero em numeros): {
    exibir(numero);
};
```

### 5.5 Interromper laço (`parar`)

Exemplo ilustrativo:

```nebula
enquanto verdadeiro: {
    parar
};
```

**Sintaxe definitiva:**

```nebula
enquanto (verdadeiro): {
    parar
}
alternativas: pare
```

### 5.6 Continuar laço (`continuar`)

Exemplo ilustrativo:

```nebula
para numero em numeros: {
    continuar
};
```

**Sintaxe definitiva:**

```nebula
continuar, continue, continua, prossiga
```

### 5.7 Seleção de casos (`combinar`)

Exemplo ilustrativo:

```nebula
combinar estado: {
    caso Ativo: {
        exibir("Ativo")
    };
    caso Inativo: {
        exibir("Inativo")
    };
    padrao: {
        exibir("Desconhecido")
    };
};
```

**Sintaxe definitiva:**

```nebula
mantem como está acima
```

---

## 6. Operadores e expressões

### 6.1 Atribuição

Operador previsto: `=`.

Exemplo ilustrativo:

```nebula
idade = 21
```

**Sintaxe definitiva:**

```nebula
idade = 21;
```

### 6.2 Operadores aritméticos

Operadores previstos: `+`, `-`, `*`, `/`, `%`.

Exemplo ilustrativo:

```nebula
variavel resultado: i32 = (10 + 5) * 2 - 3
```

**Sintaxe definitiva:**

```nebula
variavel resultado: i32 = (10 + 5) * 2 - 3;
resultado = resultado / 2;
resultado = resultado % 2;
```

### 6.3 Operadores de comparação

Operadores previstos: `==`, `!=`, `<`, `>`, `<=`, `>=`.

Exemplo ilustrativo:

```nebula
se idade >= 18: {
    exibir("Permitido")
};
```

**Sintaxe definitiva:**

```nebula
se (idade >= 18): {
    exibir("Permitido");
};
```

### 6.4 Operador lógico E

Palavra prevista: `e`.

Exemplo ilustrativo:

```nebula
se idade >= 18 e ativo: {
    exibir("Permitido")
};
```

**Sintaxe definitiva:**

```nebula
se (idade >= 18 e ativo): {
    exibir("Permitido");
};
```

### 6.5 Operador lógico OU

Palavra prevista: `ou`.

Exemplo ilustrativo:

```nebula
se administrador ou proprietario: {
    exibir("Acesso")
};
```

**Sintaxe definitiva:**

```nebula
se (administrador ou proprietario): {
    exibir("Acesso");
};
```

### 6.6 Operador lógico NÃO

Palavra prevista: `nao`.

Exemplo ilustrativo:

```nebula
se nao ativo: {
    exibir("Inativo")
};
```

**Sintaxe definitiva:**

```nebula
se (nao ativo): {
    exibir("Inativo");
};
```

### 6.7 Agrupamento de expressões

Exemplo ilustrativo:

```nebula
variavel resultado: booleano = (idade >= 18) e (ativo ou administrador)
```

**Sintaxe definitiva:**

```nebula
variavel resultado: booleano = (idade >= 18) e (ativo ou administrador);
```

---

## 7. Entrada e saída nativa

### 7.1 Exibir

Exemplo ilustrativo:

```nebula
exibir("Olá, Nebula")
exibir(42)
```

**Sintaxe definitiva:**

```nebula
exibir("Olá Mundo");
exibir(42);
exibir "Olá Mundo";
exibir 42;
alternativas: mostrar, escrever, emitir, saida
```

### 7.2 Ler arquivo

Exemplo ilustrativo:

```nebula
variavel conteudo: texto = ler_arquivo("dados.txt")
```

**Sintaxe definitiva:**

```nebula
variavel conteudo: texto = [leitura]("dados.txt");
```

### 7.3 Escrever arquivo

Exemplo ilustrativo:

```nebula
escrever_arquivo("dados.txt", "Conteúdo")
```

**Sintaxe definitiva:**

```nebula
[escrita]("dados.txt", "conteúdo");
```

### 7.4 Argumentos da linha de comando

Exemplo ilustrativo:

```nebula
variavel argumentos: lista<texto> = argumentos_cli()
```

**Sintaxe definitiva:**

```nebula
variavel argumentos: lista_texto = argumentos_cli();
```

---

## 8. Literais

### 8.1 Literal inteiro

Exemplo ilustrativo:

```nebula
variavel numero: i32 = 123
```

**Sintaxe definitiva:**

```nebula
mantem
```

### 8.2 Literal decimal

Exemplo ilustrativo:

```nebula
variavel numero: f64 = 12.50
```

**Sintaxe definitiva:**

```nebula
variavel numero: d64 = 12.50
```

### 8.3 Literal de texto

Exemplo ilustrativo:

```nebula
variavel texto: texto = "Nebula"
```

**Sintaxe definitiva:**

```nebula
mantem
```

### 8.4 Literal de caractere

Exemplo ilustrativo:

```nebula
variavel letra: caractere = 'N'
```

**Sintaxe definitiva:**

```nebula
mantem
```

### 8.5 Literais booleanos

Exemplo ilustrativo:

```nebula
variavel ligado: booleano = verdadeiro
variavel desligado: booleano = falso
```

**Sintaxe definitiva:**

```nebula
mantem
```

### 8.6 Literal nulo

Exemplo ilustrativo:

```nebula
variavel ausencia: texto = nulo
```

**Sintaxe definitiva:**

```nebula
mantem
```

---

## 9. Pontuação e delimitadores

Os símbolos abaixo são candidatos a tokens da Fase 1. A necessidade e o significado definitivo de cada um devem ser confirmados.

| Símbolo | Uso ilustrativo |
|---|---|
| `;` | Terminador padrão de instruções simples e dos blocos que o exigem; há exceções explícitas para `parar`/`pare` e para determinados blocos |
| `:` | Separar cabeçalho e bloco; introduzir tipo |
| `,` | Separar parâmetros e argumentos |
| `.` | Acessar membro de estrutura ou enum |
| `(` e `)` | Agrupar expressões e chamadas |
| `[` e `]` | Listas, acesso por indice e saídas  |
| `->` | Indicar tipo de retorno |
| `=` | Atribuição |
| `//` | Comentário de linha |

### 9.1 Dois-pontos

Exemplo ilustrativo:

```nebula
funcao iniciar(): {
};
```

**Sintaxe definitiva:**

```nebula
funcao iniciar(): {

};
```

### 9.2 Vírgula

Exemplo ilustrativo:

```nebula
funcao somar(a: i32, b: i32): {
};
```

**Sintaxe definitiva:**

```nebula
funcao somar(a: i32, b: inteiro_32): {

};
```

### 9.3 Ponto e acesso a membros

Exemplo ilustrativo:

```nebula
pessoa.nome
```

**Sintaxe definitiva:**

```nebula
mantem
```

### 9.4 Caminho de módulo

Exemplo ilustrativo:

```nebula
nomeDoModulo(nomeDoRecurso)
```

**Sintaxe definitiva:**

```nebula
mantem
```

### 9.5 Parênteses

Exemplo ilustrativo:

```nebula
somar(10, 20)
(10 + 20) * 2
```

**Sintaxe definitiva:**

```nebula
somar(10, 20);
(10 + 20) * 2;
```

### 9.6 Colchetes

Exemplo ilustrativo:

```nebula
[10, 20, 30]
numeros[0]
[escrita]()
[leitura]()
```

**Sintaxe definitiva:**

```nebula
mantem
```

### 9.7 Seta de retorno

Exemplo ilustrativo:

```nebula
funcao obter() -> texto: {
    retornar "Nebula"
};
```

**Sintaxe definitiva:**

```nebula
mantem
```

### 9.8 Comentários

Exemplo ilustrativo:

```nebula
// Este é um comentário
```

**Sintaxe definitiva:**

```nebula
para comentario: qualquer simbolo agrupado 2 vezes no inicio da linha
```

---

## 10. Identificadores e regras léxicas

### 10.1 Identificadores

Nomes de variáveis, constantes, funções, parâmetros, módulos, estruturas e enumerações.

Exemplo ilustrativo:

```nebula
variavel nome_usuario: texto = "Ana"
funcao calcular_total(): {
};
```

**Sintaxe definitiva:**

```nebula
camelCase, PascalCase ou nome_com_underline
```

### 10.2 Palavras reservadas

Lista inicial de palavras que aparecem nos exemplos deste documento. A lista final depende das decisões de sintaxe:

`variavel`, `constante`, `global`, `publico`, `privado`, `modulo`, `importar`, `estrutura`, `enumeracao`, `funcao`, `retornar`, `se`, `senao`, `enquanto`, `para`, `em`, `parar`, `continuar`, `combinar`, `caso`, `padrao`, `verdadeiro`, `falso`, `nulo`, `e`, `ou`, `nao`, `exibir`, `ler_arquivo`, `escrever_arquivo`, `argumentos_cli`.

**Sintaxe definitiva / lista aprovada:**

```nebula
variavel, var, constante, const, global, publico, pub, privado, priv,
modulo, importar, estrutura, sinonimo, sin, funcao, retornar, retorne,
volte, voltar, se, senao, enquanto, para, em, parar, pare, continuar,
continue, continua, prossiga, combinar, caso, padrao, verdadeiro, falso,
nulo, e, ou, nao, exibir, mostrar, escrever, emitir, saida, leitura,
escrita, argumentos_cli, lista, texto, caractere, car, booleano,
vazio, inteiro_i8, inteiro_i16, inteiro_i32, inteiro_i64,
inteiro_u8, inteiro_u16, inteiro_u32, inteiro_u64,
i8, i16, i32, i64, u8, u16, u32, u64, d32, d64.
```

### 10.3 Espaços, tabulações e quebras de linha

Definir como espaços, tabulações e quebras de linha se comportam entre tokens e dentro dos blocos.

**Sintaxe definitiva:**

```nebula
Espacos, tabulacoes e quebras de linha sao ignorados como separadores entre tokens. Quebras de linha nao encerram instrucoes; o ponto e virgula e obrigatorio.
```

### 10.4 Encerramento de instrução

Definir se instruções terminam por quebra de linha, ponto e vírgula ou outra regra.

**Sintaxe definitiva:**

```nebula
utiliza-se ";" como terminador obrigatório e universal para todas as instruções e declarações. Toda construção com bloco termina com "};", incluindo estruturas, enumerações, se e senao.
```

### 10.5 Delimitação de blocos

Definir como blocos começam, terminam e podem ser aninhados.

**Sintaxe definitiva:**

```nebula
Blocos sao abertos com "{" e fechados com "}". Toda construcao com bloco termina obrigatoriamente com "};". Isso inclui modulo, funcao, estrutura, sinonimo, sin, se, senao, enquanto, para, combinar e blocos isolados. Em uma condicional com alternativa, o bloco de "se" termina com "};" antes de "senao", e o bloco de "senao" tambem termina com "};". Todas as instrucoes simples, inclusive "parar" e "pare", tambem terminam com ";".
```

### 10.6 Comentários

Definir se haverá comentários de linha, de bloco ou ambos, e como serão delimitados.

**Sintaxe definitiva:**

```nebula
Comentarios de linha usam // e seguem ate a quebra de linha. Comentarios de bloco usam /* para abrir e */ para fechar. Comentarios de bloco nao podem ser aninhados na Fase 1.
```

### 10.7 Escape em textos e caracteres

Definir como representar aspas, barras invertidas, quebras de linha, tabulações e caracteres especiais.

**Sintaxe definitiva:**

```nebula
barras \n para pular linha, tabulacao nao necessaria obrigatoriamente.
```

---

## 11. Regras gramaticais gerais

Preencher depois de decidir a sintaxe concreta.

### 11.1 Ordem das declarações

**Sintaxe definitiva:**

```nebula
// Primeiro: imports e módulos necessários.
// Depois: declarações globais, constantes, estruturas e enumerações.
// Depois: funções e demais declarações locais.
// O compilador aceita declarações em qualquer ordem no mesmo módulo,
// desde que os nomes sejam resolvidos antes da validação semântica.
```

### 11.2 Escopo e aninhamento

**Sintaxe definitiva:**

```nebula
// Cada modulo, funcao, estrutura e bloco de controle cria seu escopo
// conforme as regras do elemento. Blocos podem ser aninhados livremente.
// Uma declaração local existe do ponto da declaração até o encerramento do bloco.
// Declarações internas podem ocultar nomes externos; não alteram o escopo externo.
```

### 11.3 Precedência e associatividade dos operadores

**Sintaxe definitiva:**

```nebula
// Da maior para a menor precedência:
// 1. chamadas, acesso por ponto e acesso por indice;
// 2. nao (unario);
// 3. *, /, %;
// 4. +, -;
// 5. <, >, <=, >=;
// 6. ==, !=;
// 7. e;
// 8. ou.
// Operadores binarios do mesmo nivel associam da esquerda para a direita.
// Parenteses podem alterar a ordem de avaliacao.
```

### 11.4 Conversões e compatibilidade entre tipos

**Sintaxe definitiva:**

```nebula
// Atribuicoes exigem tipos compativeis.
// Nao ha conversao implicita entre inteiros com sinal e sem sinal,
// nem entre inteiros e decimais.
// Conversoes que possam perder dados devem ser explicitas.
// Literais numericos podem receber o tipo esperado pelo contexto quando
// o valor couber no intervalo desse tipo.
// Texto, caractere e booleano nao se convertem implicitamente entre si.
```

### 11.5 Expressões válidas

**Sintaxe definitiva:**

```nebula
// Literais, identificadores, chamadas, acessos a membros e indices;
// listas e construtores de estruturas; expressoes entre parenteses;
// expressoes unarias e binarias com operadores definidos na secao 6.
// Toda expressao produz um valor tipado, exceto chamadas de retorno vazio.
```

### 11.6 Instruções válidas

**Sintaxe definitiva:**

```nebula
// Declaracoes, atribuicoes, chamadas, retornos, exibicao e operacoes
// de arquivo; blocos se/senao, enquanto, para e combinar;
// parar e continuar somente dentro de lacos.
// Instrucoes simples terminam com ponto e virgula, exceto parar/pare.
// Blocos de modulo, funcao, sin, enquanto, para, combinar e blocos isolados
// terminam com };.
// Estrutura e sinonimo terminam somente com }.
// Se sem senao termina com };. Se com senao termina com } sem ; final.
// O bloco de senao conecta-se ao bloco de se sem terminador intermediario.
```

---

## 12. Programa completo de referência

Exemplo ilustrativo, ainda não normativo:

```nebula
modulo principal: {
    publico funcao iniciar() -> vazio: {
        variavel nome: texto = "Nebula"
        variavel versao: texto = "1.0.0"

        exibir(nome)
        exibir(versao)
    };
};
```

**Sintaxe definitiva de um programa completo:**

```nebula
se (idade >= 18): {
    exibir "Maior de idade";
    se (idade = 18): {
        exibir("Você possui 18 anos");
    };
};
```

---

## 13. Registro de decisões

Use esta seção para registrar decisões que afetem mais de uma construção da linguagem.

| Assunto | Decisão | Estado |
|---|---|---|
| Delimitação de blocos | Chaves; toda construção com bloco termina com };, sem exceções | Definido |
| Encerramento de instrução | Ponto e vírgula obrigatório em instruções simples | Definido |
| Tipagem | Tipos explícitos nas declarações; aliases longos e abreviados conforme o tipo | Definido para a Fase 1 |
| Visibilidade padrão | Privada; publico/pub tornam a declaração pública | Definido |
| Escopo de variáveis | Escopo local por bloco e escopo global por modificador | Definido para a Fase 1 |
| Sintaxe de módulos | modulo nome: { ... }; e importar modulo(recurso); | Definido |
| Comentários | // linha e /* bloco */ sem aninhamento | Definido |
| Precedência de operadores | Ordem formal registrada na seção 11.3 e na gramática concreta | Definido |
| Conversões de tipos | Sem conversões implícitas potencialmente destrutivas | Definido para a Fase 1 |
| Palavras reservadas definitivas | Lista inicial registrada na seção 10.2; aliases aceitos | Definido para a implementação inicial |

---

## 14. Critério para aprovação

Este documento poderá ser considerado especificação sintática da Fase 1 quando:

- Todas as seções **Sintaxe definitiva** estiverem preenchidas ou explicitamente marcadas como não aplicáveis.
- As palavras reservadas estiverem aprovadas.
- As regras de blocos, expressões, tipos e declarações estiverem sem ambiguidades.
- Os exemplos de programa completo forem atualizados para usar exclusivamente a sintaxe aprovada.
- A gramática puder ser implementada sem precisar inferir decisões ausentes.

**Atenção:** preencher este documento define a linguagem. A implementação do compilador deve seguir a especificação aprovada, e não o contrário.


## Conversão explícita de inteiros sem sinal

A função intrínseca `converter_u64(valor)` converte valores inteiros sem sinal de até 64 bits para `u64`. Ela aceita `u8`, `u16`, `u32` e `u64`; valores com sinal e tipos mais largos são rejeitados na análise semântica. No interpretador, a conversão preserva o valor inteiro; no backend C, gera uma conversão explícita para `uint64_t`.

Exemplo:

```nebula
var pixel: u32 = 4294967295;
var pixel_abi: u64 = converter_u64(pixel);
```
