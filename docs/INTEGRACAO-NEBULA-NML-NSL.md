# Integração Nebula + NML + NSL

Contrato de integração: 1.0.0

## Responsabilidades

| Camada | Responsabilidade |
|---|---|
| Nebula | Entrada do projeto, lógica, dados, resolução de dependências NBX e coordenação do build |
| NML | Análise NML, identidade dos elementos, árvore visual, layout, Signals e eventos |
| NSL | Análise NSL, cascata, temas, tokens e geração de Style-IR |

## Manifesto nebula.project

O manifesto é UTF-8, uma declaração por linha, chave=valor, LF, sem expansão de variáveis ou execução de conteúdo. Linhas vazias e comentários iniciados por # são ignorados.

Obrigatórias:
- format=nebula-project-v1
- entry=caminho relativo do ponto de entrada Nebula
- nml=caminho relativo de um arquivo NML (pode repetir)
- nsl=caminho relativo de um arquivo NSL (pode repetir)

Opcionais:
- style_ir=2
- output=build

Caminhos são relativos à raiz do manifesto. Caminhos absolutos, componentes .., caminhos vazios, duplicatas de chaves escalares e extensões divergentes são erros. A resolução final deve permanecer dentro da raiz.

Exemplo:

    format=nebula-project-v1
    entry=src/main.nbx
    nml=src/ui/app.nml
    nml=src/ui/login.nml
    nsl=src/styles/theme.nsl
    style_ir=2
    output=build

## Contratos de IR e identidade

- NML IR representa a estrutura e semântica da interface.
- IDs de elemento são inteiros não nulos e únicos na árvore do documento.
- Style-IR v1 e v2 preservam os registros-base N e P; novos builds integrados exigem v2.
- element_id no registro N aponta para o ID do elemento NML, não para índice de array nem ID interno do nó NSL.
- IDs não são renumerados durante a associação.
- Nó de estilo sem elemento correspondente é erro; elemento sem estilo é permitido.
- IDs repetidos, referências ambíguas, faixas de propriedades inválidas, versão major desconhecida, cabeçalho incompleto ou documento parcialmente válido bloqueiam a integração.
- O consumidor valida Style-IR integralmente antes de aplicar propriedades.
- NML permanece proprietária do layout determinístico e do renderer de referência. NSL não cria uma árvore ou motor de layout concorrente.

## Diagnósticos

Formato: NINT-GRUPO-NÚMERO, com arquivo, linha, coluna, fase e mensagem.
- PROJ: manifesto e caminhos.
- DEP: dependências e ciclos.
- IR: versão, estrutura e serialização.
- ID: identidade e referências.
- COMP: falha de compilador ou ferramenta.

Erros bloqueiam o build. Propriedades sem mapeamento podem permanecer na IR e gerar avisos, nunca ser descartadas silenciosamente.

## Binding explícito de estilos no manifesto

Cada binding associa um elemento NML a um estilo NSL. O elemento é identificado por seu nome e tag, e o driver obtém o ID determinístico da NML IR; não é necessário copiar IDs numéricos manualmente.

Formato (campos separados por `|`, sem o caractere `|` dentro dos valores):

```ini
binding=src/ui/app.nml|src/styles/theme.nsl|botao_primario|salvar|botao||escuro|1280|720|paisagem|1000
```

Ordem dos campos: arquivo NML, arquivo NSL, nome do estilo, nome do elemento NML, tag do elemento, referência NSL (vazia ou `-` quando ausente), tema (`-` para o tema padrão), largura, altura, orientação e densidade em milésimos. O elemento deve existir exatamente uma vez no documento. IDs repetidos em bindings do mesmo documento são rejeitados.

## Build de integração

O driver `tools/nebula-integrate.sh` coordena os comandos:
- `nebula check` e `nebula emit-c` para validar e gerar C da entrada de lógica, seguido de link nativo com `cc`;
- CLI NML: `elements` e `style-check`;
- CLI NSL: `check` e `emit-ir-v2`;
- `tools/merge-style-ir-v2.py` para combinar os resultados em uma Style-IR v2 por documento NML.

O CLI NML deve ser compilado como executável nativo com `bash tools/build-cli.sh` no repositório NML (o interpretador Nebula ainda não é adequado para esse caminho de CLI recursivo). O CLI NSL pode ser instalado pelo instalador oficial ou executado pelo launcher de desenvolvimento `tools/nsl-cli.sh` do repositório NSL. Configure `NML_BIN` e `NSL_BIN` com os caminhos dos executáveis; para o launcher `.sh`, o driver o invoca via Bash. O CLI NML oferece `check`, `elements`, `style-check` e `render`; `render` rasteriza a árvore NML + Style-IR v2 por CPU e emite PPM P3 em stdout. O CLI NSL oferece `check`, `dependencies` e `emit-ir-v2`.

Exemplo de execução a partir da raiz do projeto:

```sh
NEBULA_BIN=nebula \
NML_BIN=/caminho/para/Nebula-Markup-Language/build/nml \
NSL_BIN="/caminho/para/Nebula-Stylish-Language/tools/nsl-cli.sh" \
bash /caminho/para/Nebula/tools/nebula-integrate.sh nebula.project
```

A saída contém um executável nativo de lógica Nebula (`nebula_logic`), seu C gerado, um arquivo `.nslir` e um preview `.ppm` por documento NML, fontes transitivas das três linguagens e um pacote `nebula-integrated.tar.gz`, preservando a hierarquia relativa dentro do diretório definido por `output=`. Todos os bindings de um mesmo documento devem compartilhar viewport, orientação e densidade. O executável `nebula_logic` é o componente de lógica compilado; o preview é uma renderização estática de host. Eles ainda não compartilham um ABI de UI nem um event loop interativo, portanto o pacote é um build integrado e validado, não um único executável gráfico. O processo falha sem gerar sucesso se qualquer fonte, binding, versão ou referência for inválida.

## Ordem de compilação

1. Validar manifesto e confinar caminhos à raiz.
2. Resolver o grafo de dependências Nebula.
3. Analisar fontes NML e produzir NML IR.
4. Obter IDs estáveis da NML IR.
5. Analisar fontes NSL e resolver cascata/temas para esses IDs.
6. Emitir Style-IR v2 e validar o contrato.
7. Associar Style-IR à NML IR e rejeitar referências sem destino.
8. Entregar IRs validadas ao runtime (Etapa 2).

## Limite atual do host

O runtime/CLI atual do Nebula expõe leitura e escrita de arquivos e compilação de módulos NBX, mas não oferece API pública de criação de processos para invocar outros executáveis. A coordenação entre os três compiladores usa, portanto, um driver de host. O driver não simula compilação: exige executáveis NML e NSL e propaga seus códigos de saída.

## Compatibilidade

Mudanças incompatíveis exigem nova versão major do manifesto/contrato e testes nos três repositórios. O contrato NSL-NML existente continua sendo a autoridade para serialização Style-IR; este documento define as regras do projeto composto.

## Status da Etapa 1 — Concluída

A primeira etapa está implementada. O fluxo validado cobre:
- manifesto `nebula.project` e resolução de imports Nebula;
- CLI nativa NML, validação de documentos, exportação de IDs determinísticos e conferência de Style-IR;
- enumeração e validação do grafo transitivo NSL por `nsl dependencies`;
- geração Style-IR v2 por binding;
- renderização CPU PPM por documento NML;
- compilação da entrada Nebula para um executável nativo de lógica;
- empacotamento das fontes NBX/NML/NSL, dependências NSL, lógica nativa, Style-IR e previews;
- combinação de múltiplas saídas, remapeamento de IDs locais e offsets de propriedades;
- deduplicação de metadados globais e validação de referências;
- confinamento de fontes, dependências e artefatos à raiz do projeto;
- teste ponta a ponta com duas instâncias de componentes NML e dois bindings NSL.

A validação automatizada está distribuída entre os workflows de integração do Nebula, CLI/imports da NML e CI do NSL. O orquestrador é um driver de host no repositório Nebula porque o runtime atual ainda não expõe uma API pública para iniciar processos externos. Essa limitação não impede o build integrado; a execução unificada do runtime pertence à Etapa 2.
