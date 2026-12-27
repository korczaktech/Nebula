# Nebula — Documentação da Linguagem e do Compilador

**Projeto:** Nebula  
**Extensão:** .nbx  
**Estado documentado:** implementação presente na branch main  
**Compilador:** Stage2, escrito em Nebula  
**Backend nativo atual:** C11

> Esta documentação descreve o código presente no repositório. Recursos planejados para fases futuras não são apresentados como funcionalidades disponíveis. Quando o suporte difere entre gramática, interpretador e backend, essa diferença é indicada.

## Índice

1. Visão geral
2. Arquitetura do compilador
3. Módulos internos
4. CLI
5. Estrutura de programas
6. Declarações e módulos
7. Tipos e valores
8. Estruturas e enumerações
9. Funções
10. Controle de fluxo
11. Expressões e operadores
12. Listas e textos
13. Entrada e saída
14. Erros e validações
15. Interpretador e runtime
16. IR e otimização
17. Backend C11
18. Exemplo completo
19. Limites atuais e roadmap
20. Testes

---

## 1. Visão geral

Nebula é uma linguagem compilada de médio nível. Seu objetivo é combinar praticidade, legibilidade, controle explícito e desempenho.

A linguagem utiliza palavras-chave em português, tipos explícitos, funções, estruturas, enumerações, módulos, listas, controle de fluxo e operações básicas de sistema.

O compilador também possui um interpretador próprio. Existem, portanto, dois caminhos principais:

- **Execução interpretada:** o comando nebula run carrega o projeto e executa a AST no interpretador Nebula.
- **Geração nativa:** o comando nebula emit-c converte o programa para C11. O código gerado pode ser compilado por um compilador C compatível.

O compilador e seus módulos são implementados em arquivos .nbx. C11 é um alvo de geração nativa, não a linguagem-fonte do compilador.

### 1.1 Princípios

- Sintaxe direta para operações comuns.
- Tipos e regras verificáveis antes da execução.
- Mensagens de erro com localização.
- Separação entre linguagem, runtime, IR e backend.
- Caminho de evolução para recursos de baixo nível sem tornar o uso cotidiano desnecessariamente complexo.

### 1.2 Vocabulário

| Termo | Significado |
|---|---|
| Fonte | Arquivo Nebula com extensão .nbx. |
| Token | Unidade léxica reconhecida pelo Lexer. |
| AST | Árvore Sintática Abstrata produzida pelo Parser. |
| Semântica | Verificações de nomes, escopos, tipos e uso válido. |
| IR | Representação intermediária independente de arquitetura. |
| Backend | Componente que transforma a IR em uma saída específica. |
| Runtime | Recursos necessários durante a execução. |
| Módulo | Arquivo ou agrupamento lógico que fornece declarações. |

## 2. Arquitetura do compilador

O pipeline principal é:

    Arquivo .nbx
        |
        v
    CLI (main.nbx)
        |
        v
    Carregador de projeto (projeto.nbx)
        |
        v
    Lexer (lexer.nbx) -> Tokens (token.nbx)
        |
        v
    Parser (parser.nbx)
        |
        v
    AST (ast.nbx)
        |
        v
    Análise semântica (semantica.nbx)
        |
        +---------------------------+
        |                           |
        v                           v
    Interpretador                Codegen
    (interpretador.nbx)              |
                                     v
                              Tabela de símbolos
                              AST para IR
                                     |
                                     v
                              Validação da IR
                                     |
                                     v
                              Otimização da IR
                                     |
                                     v
                              Backend C11
                                     |
                                     v
                                  arquivo .c

### 2.1 Execução interpretada

O comando run carrega o projeto e seus módulos, valida a AST e entrega o programa ao interpretador. O interpretador registra funções e tipos, inicializa declarações globais e executa o ponto de entrada.

### 2.2 Geração C11

O comando emit-c carrega o projeto, executa a análise semântica, converte a AST para IR, valida e otimiza essa representação e solicita ao backend a escrita do C11.

## 3. Módulos internos

Os módulos abaixo correspondem aos arquivos atuais de source/. As funções auxiliares privadas podem mudar durante a implementação; as APIs públicas são as interfaces oferecidas aos demais módulos.

### 3.1 token.nbx — Tokens e literais

Define a representação dos elementos reconhecidos pelo Lexer.

**Tipos públicos:**

- TipoToken: identificador, tipo de lista, inteiro, decimal, texto, caractere, palavra reservada, operador, delimitador, pontuação e fim de arquivo.
- TipoValorLiteral: inteiro, decimal, texto, caractere, booleano, nulo ou ausência de literal.
- ValorLiteral: armazena o valor tipado de um literal.
- Token: categoria, lexema, linha, coluna, intervalo de origem e valor literal.

**Funções públicas:**

- valor_literal_nenhum(): cria um literal sem valor.
- valor_literal_inteiro(valor): cria um literal inteiro preservando a representação textual.
- valor_literal_decimal(valor): cria um literal decimal.
- valor_literal_texto(valor): cria um literal de texto.
- valor_literal_caractere(valor): cria um literal de caractere.
- valor_literal_booleano(valor): cria um literal booleano.
- valor_literal_nulo(): cria um literal nulo.
- token_novo_com_intervalo(tipo, valor, intervalo): cria token com posição de origem.
- token_com_literal(tok, literal): associa o valor literal ao token.
- tipo_token_texto(tipo): converte a categoria do token em texto.

### 3.2 ast.nbx — Árvore Sintática Abstrata

Define as estruturas que representam um programa após a análise sintática.

**Posições e intervalos:**

- Posicao: linha, coluna e deslocamento.
- Intervalo: posição inicial e final.
- posicao_nova, intervalo_novo, intervalo_vazio: criam posições e intervalos.
- intervalo_unir: combina dois intervalos.
- intervalo_valido: verifica a validade de um intervalo.

**Categorias da AST:**

- TipoItem: diferencia itens de declaração e instrução.
- TipoVisibilidade e TipoArmazenamento: representam visibilidade e armazenamento.
- TipoDeclaracao: importação, módulo, variável, constante, estrutura, enumeração e função.
- ClasseTipo: inteiro, decimal, booleano, caractere, texto, vazio, nulo, lista e tipo nomeado.
- TipoInstrucao: atribuição, retorno, exibição, escrita de arquivo, condicional, laços, combinação, parar, continuar, bloco e expressão.
- TipoExpressao: literal, identificador, operação unária/binária, chamada, acesso a campo, índice, lista, estrutura, leitura de arquivo e argumentos CLI.
- OperadorUnario e OperadorBinario: operadores representados na AST.

**Estruturas principais:**

- Programa e Item: raiz e itens do arquivo.
- Declaracao, Importacao e Modulo: declarações e dependências.
- Variavel e Constante: valores declarados.
- Estrutura, Campo, Enumeracao e VarianteEnumeracao: tipos compostos.
- Funcao e Parametro: assinaturas e corpos de função.
- Tipo: representação de tipos.
- Bloco e Instrucao: comandos executáveis.
- Atribuicao, Retorno, Exibicao, EscritaArquivo, Condicional, Enquanto, Para, Combinar e Caso: formas de instrução.
- Expressao, ValorCampo e Literal: valores e operações.

**Construtores públicos:**

- modificadores_padrao(): cria modificadores padrão.
- tipo_inteiro(sinalizado, largura): constrói tipo inteiro.
- tipo_decimal(largura): constrói tipo decimal.
- tipo_simples(classe): constrói tipo primitivo.
- tipo_lista(elemento): constrói lista tipada.
- tipo_nomeado(nome): constrói tipo definido pelo programador.
- programa_novo(itens, intervalo): cria um programa.
- programa_limpar(programa): limpa dados temporários da representação.
- bloco_novo(instrucoes, intervalo): cria um bloco.
- expressao_nova(tipo, intervalo): cria expressão.
- expressao_identificador(nome, intervalo): cria referência a identificador.
- expressao_literal(literal, intervalo): cria expressão literal.
- expressao_binaria(esquerda, operador, direita, intervalo): cria expressão binária.
- declaracao_vazia e instrucao_vazia: criam valores vazios.
- item_declaracao_novo e item_instrucao_novo: encapsulam itens na AST.

### 3.3 lexer.nbx — Análise léxica

Converte o texto de origem em tokens e mantém cursor, linha, coluna e deslocamento em bytes.

**Responsabilidades:**

- reconhecer identificadores e palavras reservadas;
- reconhecer tipos de lista com prefixo lista_;
- reconhecer inteiros e decimais;
- reconhecer textos, caracteres e escapes;
- ignorar espaços e comentários;
- reconhecer operadores, delimitadores e pontuação;
- detectar tokens e literais inválidos;
- produzir diagnósticos com linha e coluna.

**Tipos públicos:**

- Lexer: estado de leitura do código.
- ErroLexico: mensagem e posição do erro.
- ResultadoLexico: sucesso, tokens e eventual erro.

**Funções públicas:**

- lexer_novo(codigo): prepara o Lexer.
- lexer_tokenizar(lex): executa a tokenização.
- lexer_tokens_anexar(tokens, novos): combina listas de tokens.
- lexer_limpar_estado(): reinicia estado auxiliar.
- formatar_erro_lexico(err): formata uma mensagem legível.

### 3.4 parser.nbx — Análise sintática

Recebe o código-fonte, utiliza o Lexer e constrói a AST.

**Declarações reconhecidas:** variáveis, constantes, importações, módulos, estruturas, enumerações e funções.

**Instruções reconhecidas:** declarações locais, atribuições, chamadas, construtores, retorno, exibição, escrita de arquivo, condicionais, laços enquanto/para, combinar/caso/padrao, parar, continuar e blocos.

**Expressões reconhecidas:** literais, identificadores, listas, construtores, chamadas, acesso a campos e índices, leitura de arquivo, argumentos CLI e operadores.

**Funções públicas:**

- parser_analisar(codigo): analisa o código e retorna a AST.
- parser_validar(codigo): informa se a análise sintática foi bem-sucedida.
- parser_obter_programa(codigo): analisa e disponibiliza o programa.
- parser_resultado_valido(): informa o resultado da última análise.
- parser_erro_mensagem(): retorna a mensagem do último erro.
- parser_erro_linha() e parser_erro_coluna(): retornam a posição do erro.

O Parser mantém contexto de laços para rejeitar usos inválidos de comandos de controle. A semântica complementa essa verificação.

### 3.5 projeto.nbx — Carregamento e resolução de módulos

Transforma um arquivo de entrada em um projeto completo, carregando arquivos importados.

**Responsabilidades:**

- canonicalizar caminhos;
- resolver importações relativamente ao arquivo importador;
- carregar módulos transitivos;
- evitar carregar o mesmo caminho repetidamente;
- detectar ciclos e colisões de nomes;
- impedir caminhos fora da raiz permitida;
- limitar tamanho e profundidade do grafo.

**Limites atuais:** até 512 módulos por projeto e profundidade máxima de 200 módulos em uma cadeia de carregamento.

Para um módulo chamado biblioteca, o carregador procura nesta ordem:

1. biblioteca.nbx;
2. biblioteca/main.nbx;
3. biblioteca/mod.nbx;
4. biblioteca/biblioteca.nbx.

**Tipo público:** Projeto, com sucesso, erro, entrada, programa e arquivos carregados.

**Funções públicas:**

- projeto_carregar(caminho): carrega arquivo e dependências.
- projeto_modulos_deduplicados(programa): verifica duplicações de módulos.
- projeto_limite_modulos_disponivel(carregados, em_carga): verifica limite de módulos.
- projeto_limite_profundidade_disponivel(em_carga): verifica limite de profundidade.
- projeto_limpar_cache(): limpa dados temporários.

### 3.6 semantica.nbx — Análise semântica

Verifica se um programa sintaticamente válido também faz sentido segundo as regras da linguagem.

**Responsabilidades:**

- registrar símbolos e tipos;
- manter escopos;
- coletar exportações;
- resolver nomes e tipos nomeados;
- verificar declarações duplicadas;
- validar variáveis e constantes;
- impedir atribuição a constantes;
- verificar compatibilidade de tipos;
- validar parâmetros e argumentos;
- validar campos e variantes;
- verificar condições booleanas;
- verificar retornos;
- verificar uso de parar e continuar;
- verificar limites de literais numéricos.

**Tipo público:** ResultadoSemantica, com validade e mensagens de erro.

**Funções públicas:**

- analisar(programa): executa a análise semântica.
- semantica_limpar_estado(): limpa símbolos, erros, exportações e contexto entre análises.

Os diagnósticos possuem códigos e mensagens. A posição de origem é obtida dos intervalos da AST.

### 3.7 interpretador.nbx — Execução direta

Executa uma AST no runtime Nebula.

**Representações internas:**

- TipoValorRuntime e ValorRuntime: categorias e conteúdo de valores.
- VariavelRuntime: variável e estado de mutabilidade.
- FuncaoRuntime: função registrada.
- EstruturaRuntime e EnumeracaoRuntime: tipos compostos registrados.
- ImportacaoRuntime: recursos importados.
- FluxoRuntime: estado normal, retorno, interrupção ou continuação.

**Responsabilidades:**

- registrar funções e tipos;
- inicializar declarações globais;
- executar importações;
- manter variáveis e escopos;
- avaliar expressões;
- executar chamadas;
- construir estruturas;
- executar atribuições e blocos;
- controlar retornos e laços;
- disponibilizar argumentos CLI;
- detectar e propagar erros.

**Função pública:**

- interpretador_executar(programa, argumentos): executa o programa e retorna ResultadoExecucao.

**Ponto de entrada:** o interpretador reconhece principal e main. Se um desses nomes já tiver sido chamado explicitamente durante a inicialização global, não deve executá-lo novamente de forma automática.

### 3.8 runtime_texto.nbx — Primitivas de texto, números e caminhos

Agrupa operações usadas pelo compilador e por outros módulos. Várias funções são fachadas para intrínsecos nativos do executável.

**Tipos públicos:**

- ResultadoInteiro: indicador de sucesso e valor inteiro textual.
- ResultadoDecimal: indicador de sucesso, valor decimal e informação de finitude.

**Funções públicas:**

| Função | Finalidade |
|---|---|
| texto_de_u64 | Converte inteiro sem sinal para texto. |
| tamanho_bytes_texto | Mede texto em bytes. |
| caractere_em_byte | Obtém caractere associado a posição em bytes. |
| tamanho_texto | Mede o comprimento segundo a primitiva do runtime. |
| caracteres_texto | Converte texto em lista de caracteres. |
| tamanho_lista_car | Conta itens de uma lista de caracteres. |
| tamanho_bytes_car | Mede um caractere em bytes. |
| eh_espaco | Verifica espaço em branco. |
| eh_alfabetico | Verifica caractere alfabético. |
| eh_digito_ascii | Verifica dígito ASCII. |
| car_para_texto | Converte caractere em texto. |
| juntar_caracteres | Concatena caracteres. |
| comeca_com | Verifica prefixo. |
| remover_prefixo | Remove prefixo. |
| contem_texto | Procura texto dentro de outro. |
| substituir_texto | Substitui ocorrências. |
| converter_i128 | Converte texto em inteiro de precisão ampla. |
| operar_i128 | Executa operação inteira de precisão ampla. |
| comparar_i128 | Compara inteiros de precisão ampla. |
| texto_de_d64 | Converte decimal para texto. |
| converter_d64 | Converte texto para decimal. |
| arquivo_anexar_texto | Anexa conteúdo a arquivo. |
| arquivo_existe | Verifica existência de caminho. |
| diretorio_de | Obtém diretório de caminho. |
| juntar_caminho | Combina diretório e componente. |
| caminho_canonico | Canonicaliza caminho. |
| caminho_dentro_de | Verifica se caminho está dentro de uma raiz. |
| texto_anexar_linha_mutavel | Encaminha operação nativa de anexação mutável. |
| texto_liberar_mutavel | Encaminha liberação de texto mutável. |

### 3.9 sistema.nbx — I/O e serviços do processo

Oferece interface comum para operações do sistema.

**Tipo público:** ResultadoExecucao, com indicador ok e mensagem.

**Funções públicas:**

- resultado_execucao_sucesso(): cria resultado de sucesso.
- resultado_execucao_erro(mensagem): cria resultado de erro.
- resultado_execucao_de_booleano(ok, mensagem_erro): converte booleano em resultado.
- tamanho_lista, tamanho_lista_texto e tamanho_lista_caracteres: contam itens.
- tamanho_texto: consulta comprimento de texto.
- texto_de_caractere, texto_de_u64 e texto_de_booleano: convertem valores para texto.
- juntar_textos: concatena uma lista de textos.
- juntar_textos_com_separador: concatena usando separador.
- obter_argumentos_cli(): obtém argumentos do processo.
- arquivo_existe_no_sistema(caminho): verifica existência.
- ler_arquivo(caminho): lê arquivo.
- escrever_arquivo(caminho, conteudo): grava arquivo.
- escrever_arquivo_anexar(caminho, conteudo): anexa conteúdo.
- exibir_linha(mensagem): escreve uma linha na saída padrão.

### 3.10 lib.nbx — Fachada de compilação e execução

Coordena carregador, semântica e interpretador.

**Tipo público:** ResultadoCompilacao, com sucesso, mensagem, AST e arquivos carregados.

**Funções públicas:**

- compilar_arquivo(caminho): carrega projeto e executa análise semântica.
- compilacao_limpar_programa(compilacao): limpa dados temporários da AST.
- executar_arquivo(caminho, argumentos): carrega projeto e entrega AST ao interpretador.

### 3.11 main.nbx — CLI do compilador

É o ponto de entrada do executável. Interpreta argumentos e encaminha cada comando ao módulo responsável. Os comandos atuais estão descritos na seção CLI.

### 3.12 codegen_ir.nbx — Representação intermediária

Define a IR independente de arquitetura.

**Tipos representados:** inteiros, decimais, booleanos, caracteres, textos, vazio, nulo, listas, tipos nomeados e desconhecidos.

**Expressões representadas:** constantes, variáveis, operações unárias/binárias, chamadas, acesso a campos e índices, listas, estruturas, leitura de arquivos e argumentos CLI.

**Declarações:** variáveis globais, estruturas e enumerações.

**Instruções:** declarações locais, atribuições, retornos, exibição, escrita de arquivos, condicionais, laços, combinação de casos, parar, continuar, blocos e expressões.

**Estruturas públicas:** TipoIr, ConstanteIr, ExpressaoIr, ValorCampoIr, CampoIr, DeclaracaoIr, ParametroIr, FuncaoIr, ProgramaIr, BlocoIr, CasoIr e InstrucaoIr.

Fornece construtores vazios para inicialização dessas estruturas.

### 3.13 codegen_simbolos.nbx — Tabela de símbolos da IR

Coleta informações globais e resolve nomes durante o lowering.

**Estruturas públicas:**

- SimboloIr: nome e tipo.
- AssinaturaFuncaoIr: nome, parâmetros e retorno.
- EstruturaSimbolosIr: estrutura e campos.
- EnumeracaoSimbolosIr: enumeração e variantes.
- ImportacaoSimboloIr: nome curto e nome qualificado.
- TabelaSimbolosIr: globais, funções, estruturas, enumerações e importações.
- ResultadoBuscaTipoIr e ResultadoBuscaFuncaoIr: resultados de resolução.

**Funções públicas:**

- codegen_tabela_simbolos_vazia(): cria tabela vazia.
- codegen_simbolos_coletar(programa): coleta símbolos.
- codegen_simbolos_resolver_nome(tabela, nome, prefixo): resolve nome local, importado ou qualificado.
- codegen_simbolos_buscar_global(tabela, nome): busca global.
- codegen_simbolos_buscar_funcao(tabela, nome): busca assinatura.
- codegen_simbolos_buscar_campo(tabela, nome_estrutura, nome_campo): resolve tipo de campo.

### 3.14 codegen.nbx — Lowering da AST para IR

Converte AST para representação intermediária.

**Funções públicas:**

- codegen_limpar_estado(): reinicia tabelas e contexto.
- codegen_tipo_ir(tipo): converte tipo AST para tipo IR.
- codegen_baixar_expressao(expressao): converte expressão.
- codegen_baixar_bloco(bloco): converte bloco.
- codegen_baixar_instrucao(instrucao): converte instrução.
- codegen_baixar_funcao(funcao): converte função.
- codegen_baixar_programa(programa): converte programa completo.

### 3.15 codegen_validacao.nbx — Validação da IR

Verifica se a IR pode ser consumida pelo backend.

**Tipo público:** ResultadoValidacaoIr, com validade e lista de erros.

**Função pública:** codegen_validar_programa(programa), que valida tipos, expressões, declarações, nomes, parâmetros, atribuições, retornos, condições e controle de laços.

Os erros possuem identificadores próprios, como IR001 e seguintes. A validação da IR não substitui a análise semântica da AST.

### 3.16 codegen_otimizacao.nbx — Otimização da IR

Aplica transformações conservadoras antes da emissão de código.

**Função pública:** codegen_otimizar_programa(programa).

**Transformações implementadas:**

- simplificação de negação booleana constante;
- avaliação de operações booleanas constantes compatíveis;
- redução de condicionais com condição constante;
- remoção de laços enquanto com condição literalmente falsa;
- remoção de instruções inalcançáveis após retornar, parar ou continuar;
- otimização recursiva de expressões e blocos aninhados.

A otimização atual é inicial e não representa um otimizador avançado de baixo nível.

### 3.17 codegen_backend_c.nbx — Emissão de C11

Transforma IR em código C11.

**Tipo público:** ResultadoBackendC, com sucesso, mensagem e resultado da emissão.

**Funções públicas:**

- backend_c_expressao(expressao): converte expressão IR em expressão C.
- backend_c_gerar(programa): gera código C como texto.
- backend_c_escrever(programa, destino): grava o código C em arquivo.

**Responsabilidades internas:**

- converter tipos Nebula em tipos C;
- gerar identificadores seguros e nomes qualificados;
- escapar textos e caracteres;
- emitir runtime mínimo;
- emitir estruturas, enumerações, globais e protótipos;
- emitir funções, blocos e instruções;
- emitir operações de texto, listas e arquivos;
- emitir o ponto de entrada nativo.

## 4. CLI

Os comandos atualmente expostos pela implementação de main.nbx são:

| Comando | Descrição |
|---|---|
| nebula tokens arquivo.nbx | Exibe tokens do arquivo indicado. |
| nebula parse arquivo.nbx | Analisa o projeto e exibe a AST. |
| nebula check arquivo.nbx | Carrega o projeto e executa análise semântica. |
| nebula run arquivo.nbx | Executa o programa pelo interpretador. |
| nebula run arquivo.nbx arg1 arg2 | Encaminha argumentos ao programa. |
| nebula emit-c arquivo.nbx | Gera arquivo C11 ao lado da entrada. |
| nebula emit-c arquivo.nbx -o saida.c | Define o caminho do C gerado. |
| nebula version, --version ou -V | Exibe versão. |
| nebula --help, -h ou help | Exibe ajuda. |

**Diferenças:**

- tokens analisa somente o arquivo indicado.
- parse, check e run carregam o projeto e suas importações.
- check não executa funções do programa.
- run executa pelo interpretador.
- emit-c gera C11; não é execução interpretada.

A CLI retorna código zero em caso de sucesso e diferente de zero em caso de erro.

## 4.1 Distribuição e instalação

A partir da versão 0.2.0, os releases Linux x86_64 publicam `nebula-linux-x86_64.tar.gz`. O pacote contém o executável `nebula`, `install.sh` e `uninstall.sh`.

Instalação padrão no usuário atual:

    curl -fsSL https://raw.githubusercontent.com/korczaktech/Nebula/main/scripts/install.sh | bash

O instalador coloca o executável em `~/.local/bin`, valida o pacote com SHA-256 e adiciona esse diretório ao `PATH` nos arquivos de inicialização do Bash e Zsh. Abra um novo terminal após a instalação. Para escolher outro destino, defina `NEBULA_INSTALL_DIR` antes de executar o instalador.

Remoção:

    curl -fsSL https://raw.githubusercontent.com/korczaktech/Nebula/main/scripts/uninstall.sh | bash

O pacote é publicado quando uma tag `v*` é enviada ao GitHub. O workflow compila o `source/main.nbx` usando o Stage2 versionado, executa a suíte de CLI/runtime e publica o pacote com SHA-256. A distribuição inicial é Linux x86_64; outros sistemas exigem builds e pacotes próprios.

## 5. Estrutura de programas

Um arquivo pode conter importações, módulos, variáveis, constantes, estruturas, enumerações, funções e instruções permitidas no nível superior.

Exemplo mínimo:

    funcao principal() -> vazio: {
        exibir("Ola, Nebula!");
    };

Nebula utiliza ponto e vírgula explicitamente. Instruções simples terminam com ;. Declarações de função, estruturas, enumerações, módulos e blocos compostos terminam com };. Quebras de linha não substituem terminadores.

### 5.1 Comentários

Comentário de linha começa com //.

Comentário de bloco começa com /* e termina com */. Comentários de bloco não são aninháveis.

## 6. Declarações e módulos

### 6.1 Variáveis

Variáveis possuem nome, tipo explícito e inicializador.

    variavel nome: texto = "Nebula";
    var idade: u32 = 20;

variavel e var são equivalentes. Variáveis podem receber atribuições posteriores.

### 6.2 Constantes

    constante LIMITE: u32 = 100;
    const VERSAO: texto = "0.1.0";

constante e const são equivalentes. Constantes não podem ser reatribuídas.

### 6.3 Variáveis globais

O modificador global é permitido em variáveis e constantes no nível do módulo.

    global variavel contador: i64 = 0;
    publico global constante ATIVO: booleano = verdadeiro;

### 6.4 Visibilidade

- publico ou pub: exporta declaração para outros módulos.
- privado ou priv: mantém declaração privada.
- Sem modificador: visibilidade padrão privada.

Quando visibilidade e global aparecem juntos, visibilidade vem primeiro.

### 6.5 Módulos e importações

Uma importação seleciona um recurso público de outro módulo.

    importar sistema(obter_argumentos_cli);
    importar matematica(somar);

A resolução é relativa ao arquivo que contém a importação. Importações transitivas são carregadas pelo projeto. Ciclos, arquivos ausentes, recursos privados e nomes ambíguos geram erro.

Uma declaração de módulo agrupa itens:

    modulo utilidades: {
        publico funcao identificar() -> texto: {
            retornar "utilidades";
        };
    };

## 7. Tipos e valores

### 7.1 Inteiros com sinal

| Tipo | Largura |
|---|---:|
| i8 | 8 bits |
| i16 | 16 bits |
| i32 | 32 bits |
| i64 | 64 bits |

Aliases longos: inteiro_i8, inteiro_i16, inteiro_i32 e inteiro_i64.

### 7.2 Inteiros sem sinal

| Tipo | Largura |
|---|---:|
| u8 | 8 bits |
| u16 | 16 bits |
| u32 | 32 bits |
| u64 | 64 bits |

Aliases longos: inteiro_u8, inteiro_u16, inteiro_u32 e inteiro_u64.

### 7.3 Decimais

- d32: decimal de 32 bits.
- d64: decimal de 64 bits.

### 7.4 Outros tipos

| Tipo | Significado |
|---|---|
| booleano | Valor verdadeiro ou falso. |
| caractere ou car | Um valor escalar de caractere. |
| texto | Sequência de caracteres. |
| vazio | Ausência de valor de retorno. |
| nulo | Literal de ausência de valor. |

Literais booleanos são verdadeiro e falso. O literal nulo é nulo.

### 7.5 Literais numéricos

    variavel quantidade: i32 = 120;
    variavel proporcao: d64 = 3.1415;
    variavel mascara: u32 = 1_024;

Sublinhados podem separar dígitos. Não podem aparecer no início, no fim, consecutivos ou adjacentes ao ponto decimal.

### 7.6 Textos e caracteres

    variavel mensagem: texto = "Ola";
    variavel inicial: car = 'N';

Escapes reconhecidos: \n, \r, \t, aspas duplas escapadas, aspas simples escapadas e barra invertida escapada.

Um literal de caractere contém exatamente um valor escalar Unicode ou uma sequência de escape válida.

### 7.7 Tipos nomeados

Estruturas e enumerações podem ser usadas como tipos de variáveis, parâmetros e retornos, respeitando a análise semântica.

### 7.8 Listas tipadas

Tipos de lista usam o prefixo lista_.

    variavel ids: lista_i32 = [10, 20, 30];
    variavel nomes: lista_texto = ["Ana", "Bia"];
    variavel matriz: lista_lista_i32 = [[1, 2], [3, 4]];

O sufixo representa o tipo dos elementos. Listas aninhadas usam prefixos repetidos.

## 8. Estruturas e enumerações

### 8.1 Estruturas

    estrutura Pessoa: {
        nome: texto,
        idade: u32;
    };

    variavel pessoa: Pessoa = Pessoa(
        nome = "Ana",
        idade = 25
    );

Campos são separados por vírgula; o último termina com ponto e vírgula. A declaração termina com };. O acesso a campo utiliza ponto.

### 8.2 Enumerações

    sinonimo Estado: {
        Ativo,
        Inativo,
        Encerrado,
    };

A forma abreviada sin também é reconhecida. Variantes são acessadas com ponto, por exemplo Estado.Ativo. Variantes precisam existir e não podem ser duplicadas.

## 9. Funções

### 9.1 Declaração

    funcao somar(a: i32, b: i32) -> i32: {
        retornar a + b;
    };

Parâmetros possuem nome e tipo. O retorno é indicado por ->. Sem tipo de retorno explícito, a função é considerada vazia.

### 9.2 Retorno

    funcao saudacao() -> texto: {
        retornar "Ola";
    };

São reconhecidos retornar, retorne, volte e voltar. O valor precisa ser compatível com o tipo declarado. Funções vazias não retornam valor.

### 9.3 Chamadas

    variavel resultado: i32 = somar(10, 20);

### 9.4 Ponto de entrada

O interpretador reconhece principal e main. Recomenda-se definir apenas um ponto de entrada. O backend C11 documenta principal como entrada nativa. Para compatibilidade entre caminhos, prefira principal sem parâmetros e com retorno vazio, booleano ou inteiro.

## 10. Controle de fluxo

### 10.1 Condicional

    se (idade >= 18): {
        exibir("Maior de idade");
    };
    senao: {
        exibir("Menor de idade");
    };

A condição deve produzir booleano. Os blocos de se e senao possuem terminadores próprios.

### 10.2 Enquanto

    variavel contador: i32 = 0;
    enquanto (contador < 5): {
        exibir(contador);
        contador = contador + 1;
    };

Repete o bloco enquanto a condição for verdadeira.

### 10.3 Para

    variavel valores: lista_i32 = [10, 20, 30];
    para (valor em valores): {
        exibir(valor);
    };

Percorre os elementos de uma expressão iterável.

### 10.4 Interrupção

parar e pare encerram o laço atual.

continuar, continue, continua e prossiga avançam para a próxima iteração.

Essas instruções só podem aparecer dentro de laços.

### 10.5 Combinação

    combinar estado: {
        caso Estado.Ativo: {
            exibir("Ativo");
        };
        caso Estado.Inativo: {
            exibir("Inativo");
        };
        padrao: {
            exibir("Outro estado");
        };
    };

caso define alternativa. padrao é uma alternativa padrão opcional.

## 11. Expressões e operadores

### 11.1 Aritméticos

| Operador | Operação |
|---|---|
| + | Adição |
| - | Subtração ou sinal negativo |
| * | Multiplicação |
| / | Divisão |
| % | Módulo/resto |

### 11.2 Comparação

| Operador | Operação |
|---|---|
| == | Igual |
| != | Diferente |
| < | Menor |
| > | Maior |
| <= | Menor ou igual |
| >= | Maior ou igual |

### 11.3 Lógicos

| Operador | Operação |
|---|---|
| e | E lógico |
| ou | OU lógico |
| nao | Negação lógica |

### 11.4 Precedência

Da maior para a menor:

1. chamada, acesso a campo e índice;
2. operadores unários;
3. multiplicação, divisão e módulo;
4. adição e subtração;
5. comparação relacional;
6. igualdade e diferença;
7. e;
8. ou.

Operadores binários no mesmo nível associam da esquerda para a direita. Parênteses alteram a ordem.

## 12. Listas e textos

### 12.1 Listas

Listas são coleções tipadas. Podem ser criadas entre colchetes e acessadas por índice.

    variavel numeros: lista_i32 = [4, 8, 12];
    exibir(numeros[0]);

O índice deve ser inteiro não negativo. Acesso fora dos limites deve resultar em erro de execução.

O tipo declarado fornece contexto para lista vazia:

    variavel vazia: lista_i32 = [];

### 12.2 Textos

Textos aceitam concatenação com +, comparação e operações utilitárias do runtime.

As operações de baixo nível distinguem tamanho em bytes e comprimento em caracteres. Em UTF-8, esses valores podem ser diferentes.

### 12.3 Iteração

O laço para percorre listas e os tipos iteráveis aceitos pela implementação. Não se deve presumir que um índice em bytes equivale a um índice de caractere.

## 13. Entrada, saída e arquivos

### 13.1 Exibição

exibir, mostrar, escrever, emitir e saida são aliases reconhecidos para exibição.

    exibir("Ola");
    mostrar 42;
    saida (10 + 5);

A gramática aceita formas com e sem parênteses.

### 13.2 Leitura

A expressão [leitura](caminho) lê o conteúdo de um arquivo e produz texto.

    variavel conteudo: texto = [leitura]("entrada.txt");

### 13.3 Escrita

A instrução [escrita](caminho, conteudo); grava conteúdo.

    [escrita]("saida.txt", "Conteudo gerado");

### 13.4 Argumentos CLI

argumentos_cli() retorna os argumentos fornecidos ao programa.

    variavel argumentos: lista_texto = argumentos_cli();

Em nebula run arquivo.nbx primeiro segundo, os argumentos posteriores ao arquivo são encaminhados ao programa.

## 14. Erros e validações

### 14.1 Erros léxicos

Exemplos: caractere inválido, texto ou caractere sem fechamento, escape inválido, comentário de bloco não terminado, número malformado e tipo de lista inválido. Erros léxicos informam linha e coluna.

### 14.2 Erros sintáticos

Exemplos: ponto e vírgula ausente, delimitador sem par, expressão incompleta, declaração malformada e bloco sem fechamento. O Parser informa mensagem, linha e coluna.

### 14.3 Erros semânticos

Exemplos:

- símbolo não declarado;
- variável ou constante duplicada no mesmo escopo;
- atribuição a constante;
- incompatibilidade de tipos;
- quantidade ou tipo de argumentos incorretos;
- função ou tipo inexistente;
- campo ou variante inexistente;
- retorno incompatível;
- condição não booleana;
- parar ou continuar fora de laço;
- literal fora dos limites do tipo.

### 14.4 Erros de projeto

Exemplos: arquivo de entrada inexistente, módulo ausente, recurso importado não público, ciclo, colisão de nomes, caminho fora da raiz e limite de módulos/profundidade excedido.

### 14.5 Erros de runtime

Exemplos: divisão por zero, índice fora dos limites, chamada inválida e falha em operação de arquivo.

### 14.6 Erros da IR e do backend

A validação da IR verifica tipos não resolvidos, listas malformadas, atribuições incompatíveis, retornos, condições e controle de laços. O backend pode retornar erro ao emitir ou gravar C11.

## 15. Interpretador e runtime

O interpretador executa o programa a partir da AST e mantém estruturas para valores, variáveis, funções, estruturas, enumerações, importações, argumentos, profundidade de chamadas, fluxo de controle e erros.

A execução registra funções e tipos, inicializa declarações globais e depois executa o ponto de entrada.

### 15.1 Runtime nativo

O executável Stage2 possui intrínsecos nativos usados pelas fachadas Nebula. Eles fornecem operações de texto, arquivos, caminhos, argumentos CLI, exibição e manipulação de dados.

### 15.2 Runtime do C gerado

Cada unidade C gerada inclui runtime mínimo para listas, textos UTF-8, arquivos, exibição e argumentos CLI. As listas geradas usam alocação dinâmica e, na implementação atual documentada, permanecem alocadas até o encerramento do processo.

O runtime do interpretador e o runtime emitido em C são implementações distintas. Não se deve assumir que todos os detalhes de memória e todos os erros são idênticos nos dois caminhos.

## 16. IR e otimização

A IR é estruturada e independente de arquitetura. Nesta etapa, ela não é SSA nem CFG.

Representa tipos, constantes, expressões, globais, estruturas, enumerações, funções, parâmetros, blocos, chamadas, acessos, condicionais, laços e operações de I/O.

A IR é validada antes do backend. Isso reduz a possibilidade de emitir C a partir de uma representação inconsistente.

As otimizações atuais incluem simplificações booleanas constantes, redução de condicionais constantes, remoção de laços enquanto falsos e remoção de instruções inalcançáveis após terminadores. Não há ainda otimizações dependentes de arquitetura, alocação de registradores ou otimização agressiva.

## 17. Backend C11

O backend converte a IR em código C compatível com C11.

**Cobertura implementada/documentada:**

- inteiros com e sem sinal;
- decimais, booleanos e caracteres;
- textos e listas;
- tipos nomeados;
- variáveis globais e locais e constantes;
- estruturas e enumerações;
- funções, parâmetros, retornos e chamadas;
- operações aritméticas, comparações e operadores lógicos;
- concatenação e comparação de textos;
- acesso a campos e índices;
- construtores de estruturas;
- condicionais e laços;
- combinação de casos, parar e continuar;
- leitura e escrita de arquivos;
- exibição e argumentos CLI.

backend_c_gerar produz código C como texto. backend_c_escrever grava esse conteúdo em arquivo.

O comando atualmente exposto pela CLI é emit-c. Comandos como emit-obj e build não devem ser considerados disponíveis apenas por aparecerem em documentos antigos ou planos: a implementação atual de main.nbx é a referência para os comandos expostos.

O código gerado pode ser compilado por um compilador C compatível com C11. A disponibilidade desse compilador é uma dependência do ambiente.

## 18. Exemplo completo

    estrutura Pessoa: {
        nome: texto,
        idade: u32;
    };

    funcao criar_pessoa(nome: texto, idade: u32) -> Pessoa: {
        retornar Pessoa(
            nome = nome,
            idade = idade
        );
    };

    funcao descrever(pessoa: Pessoa) -> texto: {
        se (pessoa.idade >= 18): {
            retornar pessoa.nome + " e maior de idade";
        };
        senao: {
            retornar pessoa.nome + " e menor de idade";
        };
    };

    funcao principal() -> vazio: {
        variavel pessoas: lista_Pessoa = [
            criar_pessoa("Ana", 25),
            criar_pessoa("Bia", 16)
        ];

        para (pessoa em pessoas): {
            exibir(descrever(pessoa));
        };
    };

O exemplo reúne estrutura, funções, parâmetros tipados, retorno, lista, iteração, condição e exibição. A aceitação efetiva de cada construção depende da validação atual e do caminho de execução utilizado.

## 19. Limites atuais e roadmap

Nebula está em desenvolvimento. A arquitetura permite evoluir para uma linguagem de médio nível, mas nem todos os recursos planejados estão implementados.

### 19.1 Base atual

A implementação contém declarações, escopos, visibilidade, tipos inteiros e decimais, booleanos, caracteres, textos, vazio, nulo, listas, estruturas, enumerações, funções, retornos, condicionais, laços, operadores aritméticos/relacionais/lógicos, módulos, I/O básico, interpretador, IR, validação, otimização inicial e backend C11.

### 19.2 Fase 2 — Etapa 1: memória e ponteiros

**Estado: concluída — 25% da Fase 2.**

A Etapa 1 adiciona suporte nativo a ponteiros tipados e operações explícitas de memória no backend C11.

- Tipo de ponteiro: `ponteiro<T>`.
- Obter endereço: operador unário `&`, aplicado a uma expressão atribuível.
- Desreferenciar: operador unário `*`, para leitura e escrita através de um ponteiro tipado.
- `alocar(quantidade)`: aloca uma quantidade de bytes e retorna `ponteiro<u8>`; falha de alocação retorna ponteiro nulo.
- `realocar(ponteiro, quantidade)`: redimensiona a região e preserva o tipo do ponteiro; a quantidade representa elementos do tipo apontado. Em caso de falha, retorna ponteiro nulo e mantém a região original válida.
- `liberar(ponteiro)`: libera uma região alocada dinamicamente.
- `tamanho_de(expressao)`: gera a operação `sizeof` para o tipo da expressão.
- `alinhar(ponteiro, alinhamento)`: calcula um endereço alinhado; o alinhamento deve ser potência de dois. Valor inválido ou ponteiro nulo resulta em ponteiro nulo.

**Limites e segurança:** esses recursos são suportados pelo backend C11. O interpretador não simula endereços nativos e retorna erro explícito para essas operações; use `nebula emit-c` para gerar e executar o programa nativo. Não há ainda Borrow Checker, verificação de limites ou rastreamento de propriedade. O programa deve passar a `realocar` e `liberar` somente ponteiros válidos de memória dinâmica, nunca endereços de variáveis locais. `alinhar` não aloca memória nem aumenta a região disponível.

### 19.3 Fase 2 — Etapa 2: operações binárias e tipos avançados

**Estado: concluída — 25% da Fase 2.**

A Etapa 2 implementa operações de bits e representação de dados compatível com baixo nível.

**Tipos binários**

- \`bit\`: tipo inteiro sem sinal com representação atual de 8 bits.
- \`byte\`: tipo inteiro sem sinal de 8 bits (\`u8\`).

**Operadores**

- Deslocamento: \`<<\` e \`>>\`.
- AND bit a bit: \`&\`.
- OR bit a bit: \`|\`.
- XOR bit a bit: \`^\`.
- NOT bit a bit: \`~\`.

Os operadores bitwise exigem operandos inteiros compatíveis. Deslocamentos constantes negativos ou iguais/superiores à largura do operando são rejeitados pela análise semântica. O backend C11 gera deslocamentos com controle explícito de largura; deslocamentos à direita preservam a extensão de sinal para tipos assinados.

**Tipos compostos**

- \`uniao\`: declara uma região de memória compartilhada por campos alternativos. O construtor aceita exatamente um campo ativo, por exemplo \`Valor(inteiro = 7)\`.
- \`apelido_tipo\`: cria um nome alternativo e transparente para outro tipo, por exemplo \`apelido_tipo Contador = u32;\`.

A Etapa 2 está integrada ao Lexer, Parser, AST, análise semântica, IR, interpretador e backend C11. A suíte automatizada cobre operações positivas, rejeição de operandos bitwise não inteiros, deslocamentos inválidos, construtores de união com múltiplos campos e aliases autorreferentes.

**Limites atuais:** \`bit\` usa a representação \`u8\`; não há armazenamento físico compactado de um bit. \`uniao\` não implementa rastreamento de propriedade ou segurança de acesso ao campo ativo. Esses mecanismos pertencem a etapas posteriores.

### 19.4 Fase 2 — Etapa 3: hardware e baixo nível

**Estado: concluída — 25% da Fase 2 (75% acumulado).**

A Etapa 3 introduz recursos explícitos para código dependente da arquitetura, integrados ao Lexer, Parser, AST, análise semântica, IR e backend C11.

- `bloco_baixo_nivel: { ... };`: delimita uma região de baixo nível. A análise semântica registra o contexto e exige que assembly inline seja usado dentro dessa região.
- `volatil<T>`: qualifica um tipo inteiro como volátil. O backend preserva o qualificador C `volatile` em variáveis e acessos por ponteiro.
- `assembly("instrucoes");`: emite assembly inline GNU com qualificador volatile e clobber de memória. Deve ser uma instrução isolada dentro de `bloco_baixo_nivel`. A forma inicial aceita um literal de texto para x86_64; não há operandos nomeados nem constraints.
- `interrupcao funcao nome(quadro: ponteiro<vazio>): { ... };`: declara um handler x86_64 com ABI de interrupção. A semântica exige retorno vazio e exatamente um parâmetro `ponteiro<vazio>`. Handlers não podem ser chamados como funções comuns. O backend emite o atributo de interrupção e desativa instrumentação PGO dentro do handler.

**Backend e limites:** o caminho nativo validado usa GCC ou Clang em x86_64: `nebula check`, `nebula emit-c` e compilação do C gerado. Assembly é código nativo confiável e pode corromper registradores, memória ou fluxo de controle se estiver incorreto. `bloco_baixo_nivel` não fornece isolamento, verificação de memória nem sandbox. Não há ainda ABI de interrupção para outras arquiteturas, operandos/constraints de assembly, registradores nomeados ou instalação de handlers em uma IDT/OS.

**Interpretador:** assembly inline retorna erro explícito e handlers de interrupção não podem ser executados. O qualificador `volatil<T>` é tratado como seu tipo escalar subjacente, sem simular efeitos de memória mapeada em hardware. Para obter semântica de hardware, use o backend nativo.

A suíte automatizada cobre sintaxe e semântica positivas, rejeição de assembly fora do bloco, tipos voláteis inválidos, assinaturas inválidas, chamadas comuns a handlers, emissão C11 e compilação/execução nativa.

### 19.5 Fase 2 — Etapa 4: generics e execução sem runtime

**Estado: concluída — 25% da Fase 2. Fase 2 completa: 100%.**

A distribuição desta etapa foi mantida exatamente como definida:

| Requisito | Trabalho | Estado |
|---|---:|---|
| Generics (`<T>`) | 7% | Concluído |
| `sem_runtime` | 7% | Concluído |
| Integração entre memória, tipos e operações binárias | 3% | Concluído |
| Integração entre hardware, assembly e backend | 3% | Concluído |
| Testes completos de integração e regressão | 3% | Concluído |
| Documentação técnica e validação final da Fase 2 | 2% | Concluído |
| **Total** | **25%** | **100%** |

#### Generics

Funções podem declarar parâmetros de tipo depois do nome:

```nebula
funcao identidade<T>(valor: T) -> T: {
    retornar valor;
};

funcao somar<T>(a: T, b: T) -> T: {
    retornar a + b;
};

funcao maior<T>(a: T, b: T) -> booleano: {
    retornar a > b;
};
```

Os tipos são inferidos a partir dos argumentos. Mais de um parâmetro de tipo é aceito, e argumentos que correspondem ao mesmo parâmetro genérico precisam ter tipos compatíveis. O interpretador executa essas funções; no backend C11, funções genéricas são expandidas como macros de expressão, sem gerar uma função C com tipo fictício.

**Limites atuais dos generics:** cada função genérica deve conter uma única instrução `retornar` com uma expressão pura. A expressão pode usar literais, parâmetros, agrupamentos e operadores unários ou binários; chamadas a funções e efeitos colaterais não são permitidos. Quando o retorno usa um tipo genérico, ele corresponde ao tipo do primeiro parâmetro. A inferência usa tipos genéricos declarados diretamente nos parâmetros; estruturas genéricas e argumentos de tipo explícitos ainda não fazem parte desta versão.

#### Execução sem runtime

O modificador `sem_runtime` é aplicado à função de entrada:

```nebula
sem_runtime funcao principal() -> i32: {
    retornar 0;
};
```

O backend C11 gera um ponto de entrada `_start`, inicializa as variáveis globais, chama `principal` e encerra o processo pelo syscall Linux de saída. O caminho freestanding não emite `main`, PGO, `atexit`, I/O da biblioteca padrão ou chamadas de alocação da libc.

**Alvo suportado:** Linux x86_64 com GCC ou Clang. A função `principal` não recebe parâmetros, não pode ser genérica e retorna `vazio` ou `i32`.

O modo sem runtime mantém suporte a ponteiros, endereços, desreferência, tipos voláteis, operações binárias, aliases, uniões, assembly inline e handlers de interrupção. Não aceita tipos `texto` ou `lista`, I/O de arquivos, `exibir`, argumentos CLI nem `alocar`, `realocar` ou `liberar`. Um programa que precise de alocação deve implementar e fornecer seu próprio mecanismo compatível com o alvo.

Para gerar e compilar um executável freestanding:

```sh
nebula emit-c programa.nbx -o programa.c
cc -std=c11 -O2 -ffreestanding -fno-stack-protector -fno-pie -fno-builtin -nostdlib -no-pie -Wl,-e,_start programa.c -o programa
./programa
```

`nebula run` continua sendo a execução pelo interpretador e não produz um processo freestanding. Para testar o binário sem runtime, compile o C emitido com as opções acima. A suíte de CI verifica também que o executável não possui símbolos externos indefinidos.

A regressão da etapa exercita generics no interpretador e no C nativo, tipos genéricos incompatíveis, operações genéricas inválidas, ponteiros, memória volátil, operações binárias, assembly, handlers de interrupção e programas freestanding mínimos e integrados.

### 19.6 Fase 3 — Etapa 1: orientação a objetos e paradigmas

**Estado: concluída — 25% da Fase 3.** A Fase 3 continua em andamento; as etapas 2, 3 e 4 ainda não foram implementadas.

A distribuição da etapa foi mantida exatamente como definida:

| Requisito | Percentual | Estado |
|---|---:|---|
| `classe` | 5% | Concluído |
| `proprio` | 3% | Concluído |
| `novo` | 3% | Concluído |
| `interface` / `contrato` | 5% | Concluído |
| `implementar` | 4% | Concluído |
| Integração de métodos, campos e despacho de interfaces | 2% | Concluído |
| Testes, integração e documentação | 3% | Concluído |
| **Total** | **25%** | **100%** |

#### Classes, campos e métodos

Classes agrupam campos e métodos. Campos podem ser lidos e escritos por acesso de membro. Métodos são declarados dentro do corpo da classe e chamados pela instância:

```nebula
classe Contador: {
    valor: i32;

    funcao atual() -> i32: {
        retornar proprio.valor;
    };

    funcao incrementar(passo: i32) -> i32: {
        proprio.valor = proprio.valor + passo;
        retornar proprio.valor;
    };
};

funcao principal() -> i32: {
    variavel contador: Contador = novo Contador(valor = 7);
    contador.incrementar(2);
    retornar contador.atual();
};
```

O parâmetro `proprio` é implícito e representa uma referência mutável à instância. No backend C11, os métodos recebem um ponteiro para a instância e acessam os campos por `->`. No interpretador, a instância é atualizada após a chamada para preservar a mesma semântica observável.

`novo` constrói uma instância de classe e exige que todos os campos sejam inicializados exatamente uma vez. A instância tem semântica de valor e armazenamento inline; `novo` ainda não é um alocador de heap. Estruturas continuam usando o construtor `Tipo(campo = valor)`.

#### Interfaces e contratos

Interfaces declaram assinaturas de métodos, sem corpos. A declaração `implementar Interface para Classe;` verifica a conformidade da classe: todos os métodos exigidos devem existir e os tipos dos parâmetros e do retorno devem corresponder.

O despacho de métodos é estático, resolvido pelo tipo concreto da instância. A implementação atual valida contratos e encaminha chamadas diretamente ao método da classe.

**Limites atuais:** interfaces ainda não são tipos de valor; não existem variáveis ou parâmetros de interface, objetos de trait, tabelas virtuais, herança, classes abstratas ou despacho dinâmico. Métodos genéricos também não são suportados. A palavra `classe` é contextual no Parser para preservar o campo histórico chamado `classe` em estruturas internas do compilador.

#### Cobertura automatizada

A suíte verifica classes com campos, construtores completos, leitura e escrita de campos, chamadas de métodos, mutação por `proprio`, implementação correta e incorreta de interfaces, assinatura incompatível, método inexistente, uso inválido de `novo`, rejeição de interfaces como valores e equivalência entre interpretador e backend C11.

### 19.7 Fase 3 — Etapa 2: gerenciamento de posse (Ownership)

**Estado: concluída — 100%.** Esta etapa representa 25% da Fase 3. O Borrow Checker está integrado à análise semântica, antes do lowering e da geração C11. A matriz automatizada positiva/negativa e a validação nativa passaram na CI.

#### Operações de posse

- `mover(valor)`: transfere a posse e invalida a variável de origem. Também transfere handles de referências. Não permite descartar um ponteiro movido nem sobrescrever um destino que ainda possui um recurso.
- `emprestar(valor)`: cria uma referência compartilhada `ponteiro<T>`. Várias referências compartilhadas podem apontar para o mesmo proprietário.
- `emprestar_mutavel(valor)`: cria uma referência exclusiva `ponteiro<T>`. Não pode coexistir com empréstimos compartilhados ou mutáveis. Seu handle só pode ser transferido com `mover`.
- `clonar(valor)`: copia valores sem consumir a origem. Ponteiros brutos e agregados que contenham ponteiros são rejeitados para impedir clonagem superficial de posse.
- `destrutor(valor)`: encerra explicitamente a posse de um ponteiro obtido por `alocar` ou `realocar`. Ponteiros nulos também são aceitos. `liberar` participa da mesma análise.

#### Borrow Checker

A análise rastreia proprietários, recursos alocados, referências compartilhadas e mutáveis, aliases, ponteiros brutos derivados de `&`, transferências, parâmetros ponteiro e escopos léxicos. Ela rejeita:

- uso após movimentação ou destruição;
- movimentação, realocação ou destruição enquanto houver referências ativas;
- escrita no proprietário durante empréstimo compartilhado;
- acesso direto conflitante durante empréstimo mutável;
- coexistência de empréstimos compartilhados e mutáveis;
- cópia de referências mutáveis ou de proprietários ponteiro;
- sobrescrita de recursos ainda ativos;
- descarte de resultados de `alocar`, `realocar` ou `mover` que representem posse;
- recursos que saem do escopo ou da função sem destruição ou transferência;
- retorno e escape de referências locais;
- armazenamento de ponteiros proprietários ou emprestados em campos, índices ou listas sem rastreamento de posse;
- clonagem de estruturas que contenham ponteiros;
- destruição de ponteiros sem posse conhecida.

A análise acompanha blocos, condicionais, laços e caminhos de `combinar`. Empréstimos têm lifetime léxico e terminam no bloco em que foram criados. Parâmetros declarados como `ponteiro<T>` recebem posse: a chamada deve transferir um recurso com `mover`, fornecer um ponteiro nulo ou entregar um temporário produzido por `alocar`, `realocar` ou uma função que retorna ponteiro; a função deve destruir ou transferir o recurso recebido.

O operador de endereço `&` continua sendo uma operação de ponteiro bruto da Fase 2, não um empréstimo seguro. Seus aliases são rastreados para impedir movimentação, realocação ou destruição do proprietário enquanto estiverem ativos, mas operações por ponteiro bruto continuam sendo responsabilidade do programador.

#### Execução e integração

O backend C11 implementa as operações nativas de memória. `mover`, `clonar`, `emprestar`, `emprestar_mutavel`, `realocar`, `destrutor` e `liberar` passam pela análise de posse antes da geração de código. O interpretador executa `mover` e `clonar` por valor; operações que dependem de endereços e memória nativa exigem execução pelo backend C11 e retornam erro explícito no interpretador.

#### Restrições deliberadas desta versão

- Lifetimes são lexicais e conservadores; ainda não há análise de último uso.
- Não há contratos de empréstimo interprocedurais. Parâmetros ponteiro são proprietários por padrão; referências emprestadas não podem ser passadas a funções sem um contrato explícito de lifetime.
- A destruição é explícita; não há inserção automática de destrutores ao sair do escopo.
- Ponteiros proprietários não podem ser armazenados em campos ou listas nesta versão. Campos ponteiro podem permanecer nulos, mas transferir posse para eles é rejeitado. A posse de ponteiros globais também não é inferida como posse local pelo Borrow Checker.
- Ponteiros brutos não recebem as mesmas garantias de aliasing dos empréstimos seguros.
- O interpretador não simula endereços e liberação nativa; esses recursos são executados pelo backend C11.

Essas restrições são regras explícitas de segurança da implementação atual, não etapas pendentes da Fase 3 Etapa 2.
 
### 19.8 Tratamento estruturado de erros

O compilador implementa tratamento de erros no interpretador e no backend C11.

- 'tentar' executa um bloco protegido.
- 'capturar (erro)' declara uma variável local do tipo texto e executa o bloco de recuperação quando ocorre um erro.
- 'lancar mensagem' interrompe o bloco protegido e encaminha uma mensagem textual ao capturador mais próximo.
- 'resultado<T, E>' representa sucesso ou erro. 'Ok(valor)' cria sucesso e 'Erro(valor)' cria erro. Os membros são .ok, .valor e .erro.
- 'opcional<T>' representa presença ou ausência. 'Algum(valor)' cria um valor presente e 'Nada()' cria ausência. Os membros são .presente e .valor.
- 'propagar(resultado)' devolve o payload de Ok ou encaminha o texto de Erro como erro ao capturador mais próximo. Nesta versão, o argumento deve ser um identificador e o tipo de erro deve ser texto.
- 'converter_erro(resultado)' preserva a variante Ok e converte o payload da variante Erro para texto, produzindo resultado<T, texto>. O argumento deve ser um identificador; depois da conversão, o valor pode ser passado a 'propagar'. Os tipos de erro aceitos nesta versão são inteiro, decimal, booleano e texto.

Exemplo:

```nebula
funcao principal() -> i32: {
    variavel resposta: resultado<i32, texto> = Erro("servico indisponivel");
    tentar: {
        variavel valor: i32 = propagar(resposta);
        exibir(valor);
    };
    capturar (erro): {
        exibir(erro);
    };
    retornar 0;
};
```

O backend C11 mantém o estado de erro por thread e propaga falhas entre chamadas. Erros não capturados encerram a execução nativa; no interpretador, são devolvidos como falha de execução. O compilador verifica tipos dos payloads, aridade dos construtores e escopo da variável de captura. Esses recursos exigem runtime habilitado e não são aceitos em funções marcadas como sem_runtime. No backend C11, payloads agregados de resultado/opcional são armazenados inline até 256 bytes; exceder esse limite produz erro capturável.

### 19.9 Recursos futuros de alto nível

Ainda estão previstos:

- async/await, tarefas, canais, mutexes e atomics;
- integração com NML e NSL, eventos e estado reativo.

Esses recursos só devem ser anunciados como disponíveis quando houver implementação, validação e testes correspondentes.

### 19.10 Princípios de evolução

1. Legibilidade e previsibilidade.
2. Mensagens de erro claras.
3. Compatibilidade entre interpretador e backend quando ambos anunciarem suporte.
4. Testes positivos e negativos.
5. Separação entre linguagem, runtime, IR e backend.
6. Controle de baixo nível sem complexidade desnecessária no uso cotidiano.

## 20. Testes

O repositório contém testes de módulos e uma suíte de validação da CLI/runtime.

**Categorias cobertas:**

- tokens e erros léxicos;
- análise sintática;
- aprovação e rejeição semântica;
- resolução de módulos;
- ciclos, colisões e limites de importação;
- lowering da AST para IR;
- validação da IR;
- otimização;
- emissão C11;
- emissão e validação de recursos de hardware x86_64: blocos baixos, tipos voláteis, assembly inline e handlers de interrupção;
- validação de classes, construtores, métodos mutáveis, contratos de interfaces e equivalência entre interpretador e backend C11;
- lançamento, captura, propagação, conversão de payloads de erro, tipos resultado<T, E> e opcional<T>, incluindo validação de payloads e equivalência entre interpretador e backend C11;
- inferência e execução de funções genéricas;
- emissão e compilação freestanding sem runtime convencional, incluindo verificação de símbolos indefinidos;
- execução do C gerado;
- execução pelo comando run;
- argumentos CLI;
- erros de runtime.

### 20.1 Executar verificações

Com o executável Stage2 disponível:

    ./build/nebula-stage2 --version
    ./build/nebula-stage2 tokens arquivo.nbx
    ./build/nebula-stage2 parse arquivo.nbx
    ./build/nebula-stage2 check arquivo.nbx
    ./build/nebula-stage2 run arquivo.nbx
    ./build/nebula-stage2 emit-c arquivo.nbx

A suíte de CLI/runtime pode ser executada com:

    bash testes/validacao_cli.sh ./build/nebula-stage2

A validação de CI também recompila o Stage2, verifica as fontes do autocompilador, executa a suíte e testa o C gerado.

### 20.2 Critério de conclusão de um recurso

Um recurso não deve ser considerado concluído apenas porque o Parser reconhece sua sintaxe. Conforme aplicável, a conclusão exige:

1. tokenização correta;
2. AST correta;
3. validação semântica;
4. execução interpretada;
5. lowering e validação da IR;
6. geração C11;
7. testes positivos e negativos;
8. consistência entre os caminhos que anunciam suporte.

---

## Referências internas

- Gramática concreta: NEBULA-GRAMATICA-CONCRETA.md
- Backend C11: CODEGEN-BACKEND-C11.md
- Codegen Fase 1: CODEGEN-FASE-1.md
- Implementação: source/
- Testes: testes/
