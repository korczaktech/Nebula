#!/usr/bin/env bash
set -Eeuo pipefail

fail() { printf 'NINT-%s: %s\n' "$1" "$2" >&2; exit 1; }
manifest="${1:-nebula.project}"
[[ -f "$manifest" ]] || fail PROJ-001 "Manifesto não encontrado: $manifest"
root="$(cd "$(dirname "$manifest")" && pwd -P)"
manifest="$root/$(basename "$manifest")"
NEBULA_BIN="${NEBULA_BIN:-nebula}"
NML_BIN="${NML_BIN:-nml}"
NSL_BIN="${NSL_BIN:-nsl}"
NML_DRIVER="${NML_DRIVER:-}"
NSL_DRIVER="${NSL_DRIVER:-}"

format=""
entry=""
style_ir=""
nml_files=()
nsl_files=()
declare -A seen=()
while IFS= read -r line || [[ -n "$line" ]]; do
  line="${line%$'\r'}"
  [[ -z "${line//[[:space:]]/}" || "$line" =~ ^[[:space:]]*# ]] && continue
  [[ "$line" == *=* ]] || fail PROJ-002 "Declaração sem '=': $line"
  key="${line%%=*}"
  value="${line#*=}"
  [[ -n "$value" ]] || fail PROJ-003 "Valor vazio para '$key'."
  case "$key" in
    format|entry|style_ir|output)
      [[ -z "${seen[$key]+x}" ]] || fail PROJ-004 "Chave duplicada: $key"
      seen["$key"]=1
      ;;
    nml|nsl) ;;
    *) fail PROJ-005 "Chave desconhecida: $key" ;;
  esac
  case "$key" in
    format) format="$value" ;;
    entry) entry="$value" ;;
    style_ir) style_ir="$value" ;;
    nml) nml_files+=("$value") ;;
    nsl) nsl_files+=("$value") ;;
  esac
done < "$manifest"

[[ "$format" == "nebula-project-v1" ]] || fail PROJ-006 "Formato ausente ou não suportado."
[[ -n "$entry" ]] || fail PROJ-007 "A chave entry é obrigatória."
[[ "$style_ir" == "" || "$style_ir" == "2" ]] || fail IR-001 "A integração exige Style-IR v2."
(("${#nml_files[@]}" > 0)) || fail PROJ-008 "Informe ao menos um arquivo nml=."
(("${#nsl_files[@]}" > 0)) || fail PROJ-009 "Informe ao menos um arquivo nsl=."

declare -A seen_files=()
resolve_file() {
  local rel="$1" ext="$2"
  [[ "$rel" != /* && ! "$rel" =~ (^|/)\.\.(/|$) ]] || fail PROJ-010 "Caminho deve ser relativo e não pode conter '..': $rel"
  [[ "$rel" != *$'\n'* && "$rel" != *$'\r'* ]] || fail PROJ-011 "Caminho contém quebra de linha."
  [[ "$rel" == *"$ext" ]] || fail PROJ-012 "Extensão esperada $ext: $rel"
  [[ -f "$root/$rel" ]] || fail PROJ-013 "Arquivo não encontrado: $rel"
  local real
  real="$(realpath -e "$root/$rel")"
  [[ "$real" == "$root/"* ]] || fail PROJ-014 "Caminho escapa da raiz: $rel"
  [[ -z "${seen_files[$real]+x}" ]] || fail PROJ-015 "Arquivo declarado mais de uma vez: $rel"
  seen_files["$real"]=1
}
resolve_file "$entry" ".nbx"
for f in "${nml_files[@]}"; do resolve_file "$f" ".nml"; done
for f in "${nsl_files[@]}"; do resolve_file "$f" ".nsl"; done

command -v "$NEBULA_BIN" >/dev/null 2>&1 || fail COMP-001 "Nebula não encontrado: $NEBULA_BIN"
if [[ -z "$NML_DRIVER" ]]; then command -v "$NML_BIN" >/dev/null 2>&1 || fail COMP-002 "Compilador/driver NML não encontrado: $NML_BIN"; fi
if [[ -z "$NSL_DRIVER" ]]; then command -v "$NSL_BIN" >/dev/null 2>&1 || fail COMP-003 "Compilador/driver NSL não encontrado: $NSL_BIN"; fi

printf '[1/3] Verificando Nebula: %s\n' "$entry"
(cd "$root" && "$NEBULA_BIN" check "$entry")
printf '[2/3] Verificando fontes NML (%d)\n' "${#nml_files[@]}"
for f in "${nml_files[@]}"; do
  if [[ -n "$NML_DRIVER" ]]; then (cd "$root" && "$NEBULA_BIN" run "$NML_DRIVER" check "$f")
  else (cd "$root" && "$NML_BIN" check "$f"); fi
done
printf '[3/3] Verificando fontes NSL (%d)\n' "${#nsl_files[@]}"
for f in "${nsl_files[@]}"; do
  if [[ -n "$NSL_DRIVER" ]]; then (cd "$root" && "$NEBULA_BIN" run "$NSL_DRIVER" check "$f")
  else (cd "$root" && "$NSL_BIN" check "$f"); fi
done
printf 'NINT-OK: validação de fontes concluída.\n'
printf 'A geração/ligação de NML IR e Style-IR v2 permanece no contrato dos drivers de cada linguagem.\n'
