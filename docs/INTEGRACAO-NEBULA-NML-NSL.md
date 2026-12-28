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