# Fase 4 — Etapa 1: seleção, ABI e registradores

A Etapa 1 implementa a camada de planejamento de instruções e chamadas para x86_64 e ARM64. Ela prepara informações consumidas pela codificação de máquina da Etapa 2, sem invadir os arquivos de integração central.

## Módulos

- `selecao.nbx`: adapta operadores do AST/IR para operações de máquina; seleciona mnemonics escalares x86_64/ARM64; registra classe, forma e quantidade de operandos, condição de flags, efeitos em flags e registradores implícitos. Operações booleanas `e`/`ou` são marcadas como controle de curto-circuito, não como AND/OR bitwise.
- `abi.nbx`: implementa System V AMD64, Microsoft Win64 e AAPCS64 para parâmetros escalares inteiros, endereços e decimais; registra retornos, registradores de argumentos, preservados/voláteis, alinhamento, shadow space e red zone.
- `registradores.nbx`: Linear Scan com ordenação, expiração de intervalos, substituição do intervalo ativo de maior fim e derramamento; coloração gulosa de grafo de interferência; valida nomes/vizinhos; usa registradores preservados para intervalos que atravessam chamadas.
- `syscalls.nbx`: syscalls Linux diretas sem libc para x86_64 e ARM64: read, write, openat, close, exit, mmap e munmap, com números, registradores e quantidade de argumentos por ABI.
- `freestanding.nbx`: valida contrato sem runtime: ponto de entrada explícito e ausência de runtime Nebula, libc, TLS, inicializadores globais dinâmicos, panic runtime e alocador padrão.
- `assembly.nbx`: valida contrato de assembly inline, contagem de operandos e clobbers; rejeita registradores de pilha e clobbers duplicados.
- `etapa1.nbx`: fachada de integração para os módulos da etapa.

## Limites explícitos

A etapa seleciona instruções e produz planos de ABI/alocação; não codifica bytes nem gera executáveis. A codificação pertence à Etapa 2. A validação de assembly inline verifica o contrato e os clobbers, mas não faz parsing completo da sintaxe do assembly.

O modelo de ABI cobre argumentos escalares inteiros, endereços e decimais. Agregados, argumentos variádicos e retornos de estruturas ainda exigem regras específicas. O alocador não recebe a convenção de chamada como parâmetro: por segurança, derrama valores decimais x86_64 que atravessam chamadas, mesmo que Win64 ofereça XMM6–XMM15 preservados. AAPCS64 preserva apenas a metade inferior de V8–V15; o modelo atual de decimais Nebula é d32/d64.

A tabela de syscalls é Linux-only. Windows e macOS são retornados como não suportados; não há números de syscall inventados para esses sistemas.

## Testes

Executar com o Stage2:

```bash
build/nebula-stage2 check testes/gerador_binario/etapa1/etapa1_teste.nbx
build/nebula-stage2 run testes/gerador_binario/etapa1/etapa1_teste.nbx
```

O programa de teste retorna zero quando as verificações passam.
