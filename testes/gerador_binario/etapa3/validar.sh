#!/usr/bin/env sh
set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/../../.." && pwd)"
NEBULA_BIN="${NEBULA_BIN:-$ROOT/build/nebula-stage2}"
LINKER_TEST="$ROOT/source/binario/.etapa3_linker_test.nbx"
FORMAT_TEST="$ROOT/source/binario/formatos/.etapa3_formatos_test.nbx"

if [ ! -x "$NEBULA_BIN" ]; then
  echo "Compilador Nebula nao encontrado ou sem permissao: $NEBULA_BIN" >&2
  exit 2
fi

if [ -e "$LINKER_TEST" ] || [ -e "$FORMAT_TEST" ]; then
  echo "Arquivo temporario de teste ja existe; nenhum arquivo foi sobrescrito." >&2
  exit 3
fi

cleanup() {
  rm -f "$LINKER_TEST" "$FORMAT_TEST"
}
trap cleanup EXIT INT TERM

cp "$ROOT/testes/gerador_binario/etapa3/formatos_e_linker.nbx" "$LINKER_TEST"
cp "$ROOT/testes/gerador_binario/etapa3/formatos.nbx" "$FORMAT_TEST"

"$NEBULA_BIN" check "$LINKER_TEST"
"$NEBULA_BIN" run "$LINKER_TEST"
"$NEBULA_BIN" check "$FORMAT_TEST"
"$NEBULA_BIN" run "$FORMAT_TEST"

echo "Etapa 3: testes do linker e dos formatos concluidos."
