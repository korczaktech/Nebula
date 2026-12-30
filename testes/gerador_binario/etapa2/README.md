# Gerador binário Nebula — Etapa 2

Esta etapa implementa emissão Little Endian, encoders x86_64 e ARM64, um subconjunto SIMD e otimizações peephole. Todos os módulos são Nebula (.nbx) e não dependem de assembler externo.

## Módulos

- `source/binario/buffer.nbx`: buffer de bytes, emissão u8/u16/u32/u64, patch u32 e validação de faixa.
- `source/binario/encoder_x64.nbx`: instruções AMD64 NOP, RET, SYSCALL, MOV imediato/registrador, ADD/SUB/XOR/AND/OR/CMP entre registradores, ADD/SUB imediato, PUSH/POP, CALL/JMP/JZ/JNZ relativos. Operações de registrador aceitam larguras 8, 16, 32 e 64 bits.
- `source/binario/encoder_arm64.nbx`: NOP, RET, SVC, MOVZ/MOVK, MOV registrador, operações ADD/SUB/XOR/AND/OR/CMP, ADD/SUB imediato, B/BL/B.cond.
- `source/binario/simd_encoder.nbx`: SSE MOVUPS/ADDPS/MULPS; AVX VMOVUPS/VADDPS/VMULPS em 128/256 bits; NEON ORR vetorial, FADD e FMUL em vetores 128-bit.
- `source/binario/peephole.nbx`: remove NOPs, movimentos para o mesmo registrador e MOVs imediatos sobrescritos consecutivamente quando a largura é idêntica. Não remove operações aritméticas de valor zero, pois elas podem alterar flags.

## Contratos de operandos

- Registradores x86_64: IDs 0 a 15, seguindo a codificação GPR/XMM.
- Registradores ARM64: IDs 0 a 31.
- `InstrucaoMaquina.imediato` guarda o valor imediato ou campo de deslocamento conforme o opcode. Para CALL/JMP x86, rel32 é fornecido como padrão de 32 bits em complemento de dois. Para B/BL/B.cond ARM64, o deslocamento em bytes é fornecido em u64 em complemento de dois, relativo ao endereço da própria instrução.
- MOVZ/MOVK ARM64 usam `origem` como seletor de halfword: 0..3 em 64-bit e 0..1 em 32-bit.
- A API SIMD AVX exige `avx_habilitado = verdadeiro`. O chamador só deve habilitar após verificar CPUID, OSXSAVE e XGETBV; o encoder não presume suporte da CPU nem do sistema operacional.
- As saídas são bytes numéricos de 0 a 255. A escrita de arquivos executáveis e a integração com seções/linker pertencem a outras etapas.

## Testes

Arquivos .nbx incluídos:

- `buffer_teste.nbx`
- `encoder_x64_teste.nbx`
- `encoder_arm64_teste.nbx`
- `encoder_arm64_branch_teste.nbx`
- `encoder_arm64_alu_teste.nbx`
- `encoder_x64_controle_teste.nbx`
- `simd_teste.nbx`
- `peephole_teste.nbx`

Execute todos com:

```bash
bash testes/gerador_binario/etapa2/executar.sh build/nebula-stage2
```

Os testes foram adicionados à branch da etapa. A execução automatizada ainda precisa ser realizada em um ambiente com o Stage2 correspondente; nenhum resultado de execução é presumido nesta documentação.
