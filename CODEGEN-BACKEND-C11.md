# Backend C11 do Codegen

O backend nativo inicial do Nebula usa C11 como formato intermediario de baixo nivel. O compilador Nebula transforma o programa em AST, baixa a AST para a IR, valida e otimiza a IR, emite C11 e chama o compilador C do ambiente para produzir o artefato solicitado.

## Pipeline

1. Carregar o projeto e resolver os modulos.
2. Executar a analise semantica.
3. Converter a AST para a IR do Codegen.
4. Validar os tipos e as instrucoes da IR.
5. Aplicar as otimizacoes da IR.
6. Emitir C11 e, quando solicitado, compilar o codigo C.

O arquivo C intermediario e mantido ao lado do artefato de saida.

## Comandos

\`\`\`sh
nebula emit-c programa.nbx
nebula emit-c programa.nbx -o build/programa.c
nebula emit-obj programa.nbx
nebula emit-obj programa.nbx -o build/programa.o
nebula build programa.nbx
nebula build programa.nbx -o build/programa
\`\`\`

O comando \`emit-c\` gera apenas o fonte C. O comando \`emit-obj\` gera um objeto relocavel. O comando \`build\` gera um executavel nativo.

O compilador C usado e \`cc\` por padrao. A variavel de ambiente \`CC\` permite selecionar outro compilador C compativel com C11.

## Cobertura

O backend converte:

- Tipos inteiros com e sem sinal, decimais, booleanos, caracteres, textos, listas e tipos nomeados.
- Variaveis globais e locais, constantes, estruturas e enumeracoes.
- Funcoes, parametros, retornos, chamadas e referencias qualificadas por modulo.
- Operacoes aritmeticas, comparacoes e operadores logicos.
- Concatenacao e comparacao de textos, acesso por indice e iteracao Unicode em textos.
- Construtores de estruturas, acesso a campos e listas dinamicas.
- Condicionais, laco enquanto, iteracao para, combinar, parar e continuar.
- Leitura e escrita de arquivos, exibicao e argumentos da linha de comando.

O ponto de entrada convencional e `funcao principal()`. Ele nao recebe parametros e pode retornar `vazio`, `booleano` ou um tipo inteiro.

O backend tambem suporta ponteiros e operacoes de memoria, `bit`/`byte`, operadores bitwise, unioes, aliases, blocos de baixo nivel, tipos volateis, assembly inline e handlers de interrupcao x86_64. Funcoes genericas com uma unica expressao pura de retorno sao expandidas como macros C11 apos inferencia dos tipos dos argumentos.

Classes sao emitidas como `structs` C11. Cada metodo vira uma funcao C com nome qualificado pela classe e recebe a instancia pelo primeiro parametro, como ponteiro mutavel. Chamadas `objeto.metodo(...)` sao baixadas para chamadas diretas dessa funcao, passando o endereco do objeto. `novo Classe(campo = valor)` gera um inicializador composto do tipo da classe; nao chama `malloc` nem cria um objeto de interface.

Interfaces nao geram estruturas ou tabelas virtuais no runtime. A declaracao `implementar Interface para Classe;` e validada semanticamente e o despacho permanece estatico, resolvido pelo tipo concreto do receptor. Interfaces nao podem ser usadas como tipos de variaveis ou parametros nesta versao.

## Runtime convencional e modo freestanding

No modo convencional, cada unidade C recebe um runtime minimo para listas, textos UTF-8, arquivos, exibicao, argumentos CLI e PGO. As listas usam alocacao dinamica e permanecem alocadas ate o encerramento do processo.

O modificador `sem_runtime` em `principal` seleciona um caminho freestanding separado. O backend emite `_start`, inicializacao global e syscall Linux de saida, sem `main`, PGO, `atexit`, stdio ou alocacao da libc. O alvo atual e Linux x86_64 com GCC ou Clang. `principal` deve retornar `vazio` ou `i32`, nao recebe parametros e nao pode ser generica.

O modo freestanding aceita ponteiros, tipos volateis, operacoes binarias, aliases, unioes, assembly inline e handlers de interrupcao. Ele rejeita texto, listas, I/O, argumentos CLI e as rotinas de alocacao convencionais. O fonte C deve ser compilado com:

```sh
cc -std=c11 -O2 -ffreestanding -fno-stack-protector -fno-pie -fno-builtin -nostdlib -no-pie -Wl,-e,_start programa.c -o programa
```

As funcoes genericas atuais devem conter uma unica instrucao `retornar` com expressao pura. Nao ha ainda generics para estruturas/unioes nem argumentos de tipo explicitos. O backend C11 nao substitui o gerador binario interno; a compilacao C ainda usa o compilador C externo do ambiente.
