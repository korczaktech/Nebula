#!/usr/bin/env sh
set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/../../.." && pwd)"
NEBULA_BIN="${NEBULA_BIN:-$ROOT/build/nebula-stage2}"
LINKER_TEST="$ROOT/source/binario/.etapa3_linker_test.nbx"
FORMAT_TEST="$ROOT/source/binario/formatos/.etapa3_formatos_test.nbx"
ARTIFACT_PREFIX="/tmp/nebula-etapa3-"
BUILD_DIR="/tmp/nebula-etapa3-build-$"

if [ ! -x "$NEBULA_BIN" ]; then
  echo "Compilador Nebula nao encontrado ou sem permissao: $NEBULA_BIN" >&2
  exit 2
fi
if ! command -v python3 >/dev/null 2>&1; then
  echo "Python 3 e necessario para validar os artefatos binarios." >&2
  exit 2
fi
if [ -e "$LINKER_TEST" ] || [ -e "$FORMAT_TEST" ]; then
  echo "Arquivo temporario de teste ja existe; nenhum arquivo foi sobrescrito." >&2
  exit 3
fi
for artefato in "${ARTIFACT_PREFIX}"*.hex "${ARTIFACT_PREFIX}"*.bin; do
  if [ -e "$artefato" ]; then
    echo "Artefato temporario ja existe: $artefato" >&2
    exit 3
  fi
done

cleanup() {
  rm -f "$LINKER_TEST" "$FORMAT_TEST"
  rm -f "${ARTIFACT_PREFIX}"*.hex "${ARTIFACT_PREFIX}"*.bin
  rm -rf "$BUILD_DIR"
}
trap cleanup EXIT INT TERM

cp "$ROOT/testes/gerador_binario/etapa3/formatos_e_linker.nbx" "$LINKER_TEST"
cp "$ROOT/testes/gerador_binario/etapa3/formatos.nbx" "$FORMAT_TEST"

mkdir -p "$BUILD_DIR"

"$NEBULA_BIN" check "$LINKER_TEST"
"$NEBULA_BIN" emit-c "$LINKER_TEST" -o "$BUILD_DIR/linker.c" --no-opt
cc -std=c11 -O0 "$BUILD_DIR/linker.c" -o "$BUILD_DIR/linker" -lm
"$BUILD_DIR/linker"

"$NEBULA_BIN" check "$FORMAT_TEST"
"$NEBULA_BIN" emit-c "$FORMAT_TEST" -o "$BUILD_DIR/formatos.c" --no-opt
cc -std=c11 -O0 "$BUILD_DIR/formatos.c" "$ROOT/testes/gerador_binario/etapa3/native_stubs.c" -o "$BUILD_DIR/formatos" -lm
"$BUILD_DIR/formatos"
python3 "$ROOT/testes/gerador_binario/etapa3/validar_formatos.py"

echo "Etapa 3: testes funcionais e validacao dos formatos concluidos."
