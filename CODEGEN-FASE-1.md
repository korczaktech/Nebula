# Codegen — Fase 1

## Objetivo

A Fase 1 constrói a infraestrutura intermediária do compilador. Ela recebe a AST já analisada, converte o programa para uma representação independente de arquitetura, valida essa representação e aplica otimizações seguras.

Esta fase ainda não emite código de máquina, arquivos objeto ou executáveis. Isso pertence à Fase 2.

## Pipeline

1. Construção da tabela de símbolos a partir do programa e de seus módulos.
2. Conversão da AST para a IR.
3. Validação estrutural e de tipos da IR.
4. Otimização da IR.
5. Entrega da IR otimizada ao futuro backend.

## Representação intermediária

A IR atual é estruturada e independente de arquitetura. Ela não é SSA nem CFG nesta fase. Blocos condicionais e laços permanecem explícitos para que a Fase 2 possa convertê-los em blocos básicos, rótulos e saltos específicos do backend.

A representação contém:

- Tipos primitivos, listas e tipos nomeados.
- Constantes e expressões.
- Acesso a variáveis, campos e índices.
- Chamadas de funções e construtores de estruturas.
- Variáveis globais, constantes, estruturas e enumerações.
- Funções, parâmetros e blocos.
- Atribuições, retornos, exibição, escrita de arquivos, condicionais, laços, combinação de casos, parar e continuar.

Desconhecido é reservado para expressões cujo tipo não pôde ser inferido nesta etapa. Tipos declarados não resolvidos são rejeitados pela validação.

## API Rust

- codegen::simbolos::TabelaSimbolos::construir: coleta funções, globais, estruturas, enumerações e importações.
- codegen::baixar::baixar: converte a AST para ProgramaIr.
- codegen::validacao::validar: verifica nomes duplicados, tipos, atribuições, condições e controle de laços.
- codegen::otimizacao::otimizar: dobra constantes, simplifica condicionais constantes, remove laços falsos e elimina instruções inalcançáveis após terminadores.

## API Nebula

- codegen_baixar_programa: converte o programa AST para ProgramaIr.
- codegen_validar_programa: valida declarações, tipos, expressões, retornos e controle de laços.
- codegen_otimizar_programa: otimiza expressões booleanas e simplifica condicionais constantes, removendo instruções inalcançáveis.

## Limites intencionais desta fase

- Nenhum alvo de arquitetura é escolhido.
- Nenhum registrador ou convenção de chamada é definido.
- Nenhum código de máquina é emitido.
- Nenhum arquivo objeto ou executável é produzido.
- Não há otimizações dependentes de arquitetura.

Esses itens pertencem à Fase 2. A IR da Fase 1 funciona como contrato entre a AST/semântica e os futuros backends.

## Testes

Os testes Rust cobrem lowering de funções, parâmetros, estruturas, enumerações, globais, condicionais, laços, importações, referências qualificadas, validação e otimização. O CI também valida e executa os módulos .nbx de IR, lowering, validação e otimização.
