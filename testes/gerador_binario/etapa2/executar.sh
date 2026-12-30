#!/usr/bin/env bash
set -euo pipefail
compilador="\${1:-build/nebula-stage2}"
if [[ ! -x "$compilador" ]]; then
  echo "Compilador nao encontrado ou sem permissao de execucao: $compilador" >&2
  exit 2
fi
executar() {
  esperado="$1"
  arquivo="$2"
  saida="$(timeout 180s "$compilador" run "$arquivo")"
  if [[ "$saida" != "$esperado" ]]; then
    printf 'FALHOU: %s\nEsperado: %s\nRecebido: %s\n' "$arquivo" "$esperado" "$saida" >&2
    exit 1
  fi
  printf 'OK: %s\n' "$arquivo"
}
executar ETAPA2_BUFFER_OK testes/gerador_binario/etapa2/buffer_teste.nbx
executar ETAPA2_X64_OK testes/gerador_binario/etapa2/encoder_x64_teste.nbx
executar ETAPA2_X64_CONTROLE_OK testes/gerador_binario/etapa2/encoder_x64_controle_teste.nbx
executar ETAPA2_X64_IMEDIATO_OK testes/gerador_binario/etapa2/encoder_x64_imediato_teste.nbx
executar ETAPA2_X64_ALU_OK testes/gerador_binario/etapa2/encoder_x64_alu_teste.nbx
executar ETAPA2_ARM64_OK testes/gerador_binario/etapa2/encoder_arm64_teste.nbx
executar ETAPA2_ARM64_ALU_OK testes/gerador_binario/etapa2/encoder_arm64_alu_teste.nbx
executar ETAPA2_ARM64_BRANCH_OK testes/gerador_binario/etapa2/encoder_arm64_branch_teste.nbx
executar ETAPA2_SIMD_OK testes/gerador_binario/etapa2/simd_teste.nbx
executar ETAPA2_PEEPHOLE_OK testes/gerador_binario/etapa2/peephole_teste.nbx
echo "ETAPA2_TESTES_OK"
