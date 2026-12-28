#!/usr/bin/env bash
set -Eeuo pipefail
repo_root="$(cd "$(dirname "$0")/../.." && pwd -P)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/project/src/ui" "$tmp/project/src/styles"
printf 'funcao principal() -> i32: { retornar 0; };\n' > "$tmp/project/src/main.nbx"
printf 'interface app: {};\n' > "$tmp/project/src/ui/app.nml"
printf 'tema escuro: {};\n' > "$tmp/project/src/styles/theme.nsl"
cat > "$tmp/project/nebula.project" <<'EOF'
format=nebula-project-v1
entry=src/main.nbx
nml=src/ui/app.nml
nsl=src/styles/theme.nsl
style_ir=2
EOF
for tool in nebula nml nsl; do
  cat > "$tmp/bin/$tool" <<'EOF'
#!/usr/bin/env bash
printf '%s %s\n' "$(basename "$0")" "$*" >> "$CALL_LOG"
EOF
  chmod +x "$tmp/bin/$tool"
done
export CALL_LOG="$tmp/calls.log"
export NEBULA_BIN="$tmp/bin/nebula"
export NML_BIN="$tmp/bin/nml"
export NSL_BIN="$tmp/bin/nsl"
bash "$repo_root/tools/nebula-integrate.sh" "$tmp/project/nebula.project"
[[ "$(wc -l < "$CALL_LOG")" -eq 3 ]]
grep -q '^nebula check src/main.nbx$' "$CALL_LOG"
grep -q '^nml check src/ui/app.nml$' "$CALL_LOG"
grep -q '^nsl check src/styles/theme.nsl$' "$CALL_LOG"

# Rejeita caminho que tenta escapar da raiz.
sed 's#src/ui/app.nml#../outside.nml#' "$tmp/project/nebula.project" > "$tmp/project/invalid.project"
if bash "$repo_root/tools/nebula-integrate.sh" "$tmp/project/invalid.project" >/dev/null 2>&1; then
  echo "ERRO: caminho externo foi aceito" >&2
  exit 1
fi

# Rejeita chave escalar duplicada.
printf '\nentry=src/main.nbx\n' >> "$tmp/project/nebula.project"
if bash "$repo_root/tools/nebula-integrate.sh" "$tmp/project/nebula.project" >/dev/null 2>&1; then
  echo "ERRO: chave duplicada foi aceita" >&2
  exit 1
fi
echo "INTEGRACAO_DRIVER_TESTS_OK"
