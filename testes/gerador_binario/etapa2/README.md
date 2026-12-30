# Gerador binário Nebula — Etapa 2

Esta etapa implementa emissão Little Endian, encoders de subconjuntos definidos de x86_64 e ARM64, operações SIMD selecionadas e otimizações peephole locais. Não representa a implementação integral das ISAs x86_64/AArch64.

## Módulos

- `source/binario/buffer.nbx`: buffer de bytes, emissão u8/u16/u32/u64, patch u32 e validação de faixa.
- `source/binario/encoder_x64.nbx`: AMD64 NOP, RET, SYSCALL, MOV imediato/registrador, ADD/SUB/XOR/AND/OR/CMP entre registradores, ADD/SUB imediato, PUSH/POP, CALL/JMP/JZ/JNZ relativos. Operações de registrador aceitam larguras 8, 16, 32 e 64 bits. ADD/SUB em registrador de 64 bits aceitam apenas imediatos representáveis por int32 com extensão de sinal.
- `source/binario/encoder_arm64.nbx`: NOP, RET, SVC, MOVZ/MOVK, MOV registrador, operações ADD/SUB/XOR/AND/OR/CMP, ADD/SUB imediato (imm12 sem shift), B/BL/B.cond. Os desvios recebem deslocamento relativo em bytes, alinhado a 4, relativo ao endereço da própria instrução.
- `source/binario/simd_encoder.nbx`: SSE MOVUPS/ADDPS/MULPS; AVX VMOVUPS/VADDPS/VMULPS em 128/256 bits; NEON ORR vetorial, FADD e FMUL em vetores 128-bit (operações aritméticas em 4x f32).
- `source/binario/peephole.nbx`: remove NOPs, MOV reg,reg de 64 bits e MOVs imediatos sobrescritos consecutivamente quando a largura é idêntica, mas apenas em sequências sem desvios. Se houver CALL/JMP/Jcc/B/BL/B.cond, preserva a lista inteira: os deslocamentos relativos já calculados poderiam ficar incorretos após remoção de instruções. Preserva MOV reg,reg de 32 bits porque a escrita zera a metade alta do registrador. Não remove operações aritméticas de valor zero, pois elas podem alterar flags.

## Contratos de operandos

- Registradores GPR x86_64: IDs 0 a 15. IDs 0 a 15 para XMM nas operações SSE/AVX implementadas.
- Registradores ARM64: IDs 0 a 31.
- `InstrucaoMaquina.imediato` guarda o valor imediato ou campo de deslocamento conforme o opcode. Para CALL/JMP/Jcc x86, rel32 é fornecido como padrão de 32 bits em complemento de dois e é relativo ao endereço imediatamente após a instrução codificada. O chamador calcula esse deslocamento; esta etapa ainda não resolve rótulos nem relocations.
- Para ADD/SUB x86 de 64 bits, o campo imediato é um valor int32 com extensão de sinal: faixa positiva até 2147483647 ou valores negativos representados em complemento de dois u64 a partir de 18446744071562067968.
- Para B/BL/B.cond ARM64, o deslocamento em bytes é fornecido em u64 em complemento de dois, relativo ao endereço da própria instrução. Em B.cond, `origem` contém a condição válida (0..15); NV (15) também é codificada e tem comportamento sempre verdadeiro, igual a AL (14).
- MOVZ/MOVK ARM64 usam `origem` como seletor de halfword: 0..3 em 64-bit e 0..1 em 32-bit.
- SSE/AVX implementam operações packed single-precision (4x f32 em 128 bits; AVX também 8x f32 em 256 bits). SSE é destrutivo de dois operandos: `fonte1` deve ser igual a `destino`; `fonte2` é o segundo operando.
- AVX usa três operandos para aritmética. VMOVUPS é uma cópia e ignora `fonte1`, pois o campo VEX.vvvv é reservado.
- NEON Mover copia `fonte1` para `destino`; `fonte2` não é utilizado nessa operação.
- A API AVX exige `avx_habilitado = verdadeiro`. O chamador só deve habilitar após verificar CPUID, OSXSAVE e XGETBV; o encoder não presume suporte da CPU nem do sistema operacional.
- As saídas são bytes numéricos de 0 a 255. Escrita de executáveis e integração com seções/linker pertencem a outras etapas.

## Testes

O runner executa os casos .nbx com o compilador Stage2 informado:

```bash
bash testes/gerador_binario/etapa2/executar.sh build/nebula-stage2
```

Arquivos cobertos:
- `buffer_teste.nbx`
- `encoder_x64_teste.nbx`, `encoder_x64_controle_teste.nbx`, `encoder_x64_imediato_teste.nbx`, `encoder_x64_alu_teste.nbx`
- `encoder_arm64_teste.nbx`, `encoder_arm64_alu_teste.nbx`, `encoder_arm64_branch_teste.nbx`
- `simd_teste.nbx`
- `peephole_teste.nbx`

Os casos incluem limites Little Endian, operações ALU, imediatos com extensão de sinal, branches ARM64 positivos/negativos e inválidos, registradores SIMD altos, contratos de operandos e preservação semântica no peephole. A execução precisa ser confirmada em ambiente com o Stage2 correspondente; a documentação não presume que os testes passaram.
