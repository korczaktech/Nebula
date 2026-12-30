#!/usr/bin/env bash
set -euo pipefail

compilador="${1:?Uso: validar_elf64.sh <nebula-stage2>}"
temporario="$(mktemp -d)"
trap 'rm -rf "$temporario"' EXIT

cat > "$temporario/retorno_42.nbx" <<'NBX'
funcao principal() -> i32: {
    retornar 42;
};
NBX

echo "ELF_TEST: gerar retorno 42"
timeout 30s stdbuf -oL "$compilador" emit-binario "$temporario/retorno_42.nbx" -o "$temporario/retorno_42"
test -s "$temporario/retorno_42"
echo "ELF_TEST: validar cabecalho e segmentos"
readelf -h "$temporario/retorno_42" | grep -q "ELF64"
readelf -h "$temporario/retorno_42" | grep -q "Advanced Micro Devices X86-64"
readelf -l "$temporario/retorno_42" | grep -q "LOAD"
chmod +x "$temporario/retorno_42"
set +e
echo "ELF_TEST: executar retorno 42"
timeout 5s "$temporario/retorno_42"
status_42=$?
set -e
[[ "$status_42" -eq 42 ]]

cat > "$temporario/retorno_negativo.nbx" <<'NBX'
funcao principal() -> i32: {
    retornar -7;
};
NBX
echo "ELF_TEST: gerar retorno negativo"
timeout 30s "$compilador" emit-binario "$temporario/retorno_negativo.nbx" -o "$temporario/retorno_negativo"
chmod +x "$temporario/retorno_negativo"
set +e
echo "ELF_TEST: executar retorno negativo"
timeout 5s "$temporario/retorno_negativo"
status_negativo=$?
set -e
[[ "$status_negativo" -eq 249 ]]

cat > "$temporario/nao_suportado.nbx" <<'NBX'
funcao principal(): {
    exibir("nao suportado pelo backend freestanding");
};
NBX
if "$compilador" emit-binario "$temporario/nao_suportado.nbx" -o "$temporario/nao_suportado" >/dev/null 2>&1; then
    echo "O backend binario aceitou uma funcao fora do subconjunto implementado." >&2
    exit 1
fi

echo "OK: ELF64 freestanding x86_64 executa retorno 42 e retorno -7; casos nao suportados sao rejeitados."
