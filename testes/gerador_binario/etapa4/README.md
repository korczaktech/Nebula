# Fase 4 — Etapa 4: otimizações guiadas por perfil

Branch do agente 4 (25% da Fase 4). A implementação desta branch inclui os módulos de otimização, as ligações necessárias no pipeline/CLI C11 e os testes de regressão da etapa.

## Implementado

- **PGO:** o backend C11 coleta execuções e tempo de CPU por função/ramo/loop. O perfil é acumulável e inclui contagem global de alocações e bytes solicitados. A coleta é persistida e pode alimentar compilações seguintes.
- **Hot inlining:** o otimizador usa frequência PGO e orçamento de tamanho para inserir funções quentes no IR. A travessia agora alcança chamadas dentro de blocos, condicionais e loops; o teste end-to-end confirma que a chamada desaparece do C11 otimizado após a coleta.
- **Desvirtualização:** o módulo valida monomorfismo/maioria, contadores e requisitos de guarda/fallback. A decisão está pronta, mas o IR atual ainda não representa chamadas virtuais com alvo dinâmico; por isso, o backend preserva o despacho original em vez de emitir uma especialização especulativa insegura.
- **Layout AoS:** o passe PGO do IR reordena campos de estruturas privadas com campos primitivos e alinhamento compatível, usando frequência real de acesso. Evita mudanças quando ponteiros/endereço tornam o layout observável. O teste confirma a alteração na declaração C11.
- **Conversão AoS→SoA:** listas literais locais e quentes de estruturas privadas com campos primitivos, sem escape e usadas exclusivamente por índice+campo, são convertidas em colunas SoA. O backend copia os dados para uma arena local, reescreve os acessos e libera a arena no Drop. Fora desse subconjunto, mantém AoS.
- **Escape/stack:** listas literais locais são promovidas para stack quando todos os usos são indexações seguras e não há escape.
- **Drop:** listas locais em heap que não escapam são liberadas no fim do escopo, em retornos e em saídas de loop. Quando o valor de retorno usa a lista, o valor escalar é calculado primeiro em uma variável temporária; só depois a memória é liberada. Recursos que poderiam escapar como ponteiros/valores compostos não são liberados prematuramente.
- **Arenas:** planejamento de elegibilidade/orçamento/ordem de Drop no módulo de memória e arena real no backend para colunas SoA. Alocações gerais fora desse caminho continuam usando heap/stack convencional.
- **Ownership/SIMD:** o Borrow Checker é executado antes do IR. O planejador SIMD verifica dependências, aliasing, acesso contíguo e alinhamento, preservando fallback escalar; o módulo também oferece API que consulta diretamente o Borrow Checker.
- **Raio-X:** o comando nebula raio-x arquivo.nbx [--pgo perfil.pgo] [-o mapa.raiox] gera heatmap textual e arquivo estruturado .dados. CPU é medida em ticks de clock(); alocações/bytes são totais do processo. Cache misses são reportados como indisponíveis quando não há contador de hardware.

## Testes

- testes.nbx: 51 verificações determinísticas, com retorno 0 em caso de sucesso.
- testes/codegen_pgo_inline_hot.nbx: comprova hot inlining após coleta PGO.
- testes/codegen_pgo_layout.nbx: comprova reordenação de campos no C11 após PGO.
- testes/codegen_drop_local_lista.nbx: comprova avaliação do retorno antes do Drop e coleta de alocação real.
- testes/codegen_pgo_soa.nbx: comprova AoS→SoA, alocação em arena, acesso pelas colunas, Drop da arena e telemetria de memória.
- O workflow validacao.yml executa também os testes dos módulos e o comando Raio-X com perfil PGO real.

## Limites conhecidos

- A desvirtualização ainda não gera guardas no backend porque o IR não expõe chamadas virtuais/alvos dinâmicos; a decisão PGO é conservadora e o despacho permanece intacto.
- A conversão SoA é restrita a listas literais locais de estruturas privadas com campos primitivos e uso exclusivo por índice+campo. Casos com escape, endereço observável ou layout não provado permanecem em AoS.
- A temperatura do Raio-X é atribuída à primeira instrução da função observada; não é uma amostragem de cada instrução.
- Contadores de alocação são globais ao processo, não atribuídos a linhas individuais. Bytes representam solicitações acumuladas ao alocador, não memória viva/pico.
- Cache misses dependem de contadores de hardware e podem ficar indisponíveis neste alvo.
- Arenas para alocações gerais de função ainda não são aplicadas; a arena real desta versão atende à conversão SoA.

## Estado da validação

Os testes específicos da Etapa 4 passaram no GitHub Actions: módulos, Raio-X/PGO, layout AoS, Drop, hot inlining e SoA/arena. A execução completa do workflow ainda encontra uma falha preexistente no teste nativo de Resultado/Opcional da Fase 3 Etapa 3; o mesmo teste também falha na branch main, portanto não é uma regressão introduzida por esta etapa.
