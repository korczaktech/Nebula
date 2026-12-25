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

O ponto de entrada e \`funcao principal()\`. Ele nao recebe parametros e pode retornar \`vazio\`, \`booleano\` ou um tipo inteiro.

## Runtime gerado

Cada unidade C recebe um runtime minimo para listas, textos UTF-8, arquivos, exibicao e argumentos CLI. As listas usam alocacao dinamica e permanecem alocadas ate o encerramento do processo.

O backend C11 e o alvo nativo inicial do compilador. Recursos de fases posteriores da linguagem, como ponteiros explicitos, unsafe, assembly inline, interrupcoes e modo freestanding, ainda nao fazem parte deste alvo.
