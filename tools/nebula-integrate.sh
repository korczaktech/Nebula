#!/usr/bin/env bash
set -Eeuo pipefail

fail() { printf 'NINT-%s: %s\n' "$1" "$2" >&2; exit 1; }
script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
manifest="${1:-nebula.project}"
[[ -f "$manifest" ]] || fail PROJ-001 "Manifesto não encontrado: $manifest"
root="$(cd "$(dirname "$manifest")" && pwd -P)"
manifest="$root/$(basename "$manifest")"
manifest_real="$(realpath -e "$manifest")"
[[ "$manifest_real" == "$root/"* ]] || fail PROJ-022 "Manifesto escapa da raiz."
manifest="$manifest_real"
NEBULA_BIN="${NEBULA_BIN:-nebula}"
NML_BIN="${NML_BIN:-nml}"
NSL_BIN="${NSL_BIN:-nsl}"
CC="${CC:-cc}"
NML_TIMEOUT="${NML_TIMEOUT:-180s}"
NSL_TIMEOUT="${NSL_TIMEOUT:-180s}"
NEBULA_TIMEOUT="${NEBULA_TIMEOUT:-300s}"

format=""
entry=""
output="build"
style_ir="2"
runtime_mode="logic"
nml_files=()
nsl_files=()
nsl_dependency_files=()
bindings=()
declare -A seen=()
while IFS= read -r line || [[ -n "$line" ]]; do
  line="${line%$'\r'}"
  [[ -z "${line//[[:space:]]/}" || "$line" =~ ^[[:space:]]*# ]] && continue
  [[ "$line" == *=* ]] || fail PROJ-002 "Declaração sem '=': $line"
  key="${line%%=*}"
  value="${line#*=}"
  [[ -n "$value" ]] || fail PROJ-003 "Valor vazio para '$key'."
  case "$key" in
    format|entry|style_ir|output|runtime)
      [[ -z "${seen[$key]+x}" ]] || fail PROJ-004 "Chave duplicada: $key"
      seen["$key"]=1
      ;;
    nml|nsl|binding) ;;
    *) fail PROJ-005 "Chave desconhecida: $key" ;;
  esac
  case "$key" in
    format) format="$value" ;;
    entry) entry="$value" ;;
    style_ir) style_ir="$value" ;;
    output) output="$value" ;;
    runtime) runtime_mode="$value" ;;
    nml) nml_files+=("$value") ;;
    nsl) nsl_files+=("$value") ;;
    binding) bindings+=("$value") ;;
  esac
done < "$manifest"

[[ "$format" == "nebula-project-v1" ]] || fail PROJ-006 "Formato ausente ou não suportado."
[[ -n "$entry" ]] || fail PROJ-007 "A chave entry é obrigatória."
[[ "$style_ir" == "2" ]] || fail IR-001 "Projetos integrados exigem Style-IR v2."
[[ "$runtime_mode" == "logic" || "$runtime_mode" == "integrated" ]] || fail PROJ-026 "runtime deve ser logic ou integrated."
(("${#nml_files[@]}" > 0)) || fail PROJ-008 "Informe ao menos um arquivo nml=."
(("${#nsl_files[@]}" > 0)) || fail PROJ-009 "Informe ao menos um arquivo nsl=."
(("${#bindings[@]}" > 0)) || fail PROJ-016 "Informe ao menos um binding= para associar estilos a elementos."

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

[[ "$output" != /* && ! "$output" =~ (^|/)\.\.(/|$) ]] || fail PROJ-017 "Diretório de saída deve permanecer dentro da raiz."
output_candidate="$(realpath -m "$root/$output")"
[[ "$output_candidate" != "$root" && "$output_candidate" == "$root/"* ]] || fail PROJ-017 "Diretório de saída escapa da raiz."
mkdir -p "$output_candidate"
output_real="$(realpath -e "$output_candidate")"
[[ "$output_real" != "$root" && "$output_real" == "$root/"* ]] || fail PROJ-017 "Diretório de saída escapa da raiz."
tmp="$(mktemp -d)"
runtime_vendor_files=()
cleanup() {
  for vendor_file in "${runtime_vendor_files[@]}"; do rm -f -- "$vendor_file"; done
  rm -rf "$tmp"
}
trap cleanup EXIT

if [[ "$runtime_mode" == "integrated" ]]; then
  NML_SOURCE_DIR="${NML_SOURCE_DIR:-}"
  NSL_SOURCE_DIR="${NSL_SOURCE_DIR:-}"
  [[ -n "$NML_SOURCE_DIR" && -d "$NML_SOURCE_DIR" ]] || fail RUNTIME-001 "Defina NML_SOURCE_DIR apontando para o diretório source da NML."
  [[ -n "$NSL_SOURCE_DIR" && -d "$NSL_SOURCE_DIR" ]] || fail RUNTIME-002 "Defina NSL_SOURCE_DIR apontando para o diretório source da NSL."
  NML_SOURCE_DIR="$(realpath -e "$NML_SOURCE_DIR")"
  NSL_SOURCE_DIR="$(realpath -e "$NSL_SOURCE_DIR")"
  entry_dir="$(realpath -e "$root/$(dirname "$entry")")"
  install_runtime_module() {
    local source_file="$1"
    local module_name="$2"
    local target="$entry_dir/$module_name"
    local source_real
    [[ -f "$source_file" ]] || fail RUNTIME-003 "Módulo de runtime ausente: $source_file"
    source_real="$(realpath -e "$source_file")"
    [[ "$source_real" == "$NML_SOURCE_DIR/"* || "$source_real" == "$NSL_SOURCE_DIR/"* ]] || fail RUNTIME-004 "Módulo de runtime escapa dos diretórios de origem autorizados."
    [[ ! -e "$target" && ! -L "$target" ]] || fail RUNTIME-005 "Colisão de módulo no projeto: $target"
    cp "$source_real" "$target"
    runtime_vendor_files+=("$target")
  }
  install_runtime_module "$NML_SOURCE_DIR/main.nbx" "nml_main.nbx"
  install_runtime_module "$NML_SOURCE_DIR/nml_integrated_runtime.nbx" "nml_integrated_runtime.nbx"
  shopt -s nullglob
  nsl_modules=("$NSL_SOURCE_DIR"/*.nbx)
  shopt -u nullglob
  (("${#nsl_modules[@]}" > 0)) || fail RUNTIME-006 "Nenhum módulo Nebula foi encontrado em NSL_SOURCE_DIR."
  for module in "${nsl_modules[@]}"; do
    module_name="$(basename "$module")"
    [[ "$module_name" == nsl_*.nbx ]] || continue
    install_runtime_module "$module" "$module_name"
  done
  grep -q 'importar nml_integrated_runtime(' "$root/$entry" || fail RUNTIME-007 "A entrada integrada deve importar nml_integrated_runtime."
  grep -q 'importar nsl_runtime(' "$root/$entry" || fail RUNTIME-008 "A entrada integrada deve importar nsl_runtime."
fi

command -v "$NEBULA_BIN" >/dev/null 2>&1 || fail COMP-001 "Nebula não encontrado: $NEBULA_BIN"
command -v "$NML_BIN" >/dev/null 2>&1 || fail COMP-002 "CLI NML não encontrado. Defina NML_BIN."
command -v "$CC" >/dev/null 2>&1 || fail COMP-009 "Compilador C não encontrado: $CC";
if [[ "$NSL_BIN" == *.sh ]]; then [[ -f "$NSL_BIN" ]] || fail COMP-003 "Launcher NSL não encontrado: $NSL_BIN"; else command -v "$NSL_BIN" >/dev/null 2>&1 || fail COMP-003 "CLI NSL não encontrado. Defina NSL_BIN."; fi

run_nml() { (cd "$root" && timeout "$NML_TIMEOUT" "$NML_BIN" "$@"); }
run_nsl() {
  if [[ "$NSL_BIN" == *.sh ]]; then
    (cd "$root" && timeout "$NSL_TIMEOUT" bash "$NSL_BIN" "$@")
  else
    (cd "$root" && timeout "$NSL_TIMEOUT" "$NSL_BIN" "$@")
  fi
}
listed() {
  local needle="$1"; shift
  local item
  for item in "$@"; do [[ "$item" == "$needle" ]] && return 0; done
  return 1
}

printf '[1/5] Analisando entrada Nebula: %s\n' "$entry"
(cd "$root" && timeout "$NEBULA_TIMEOUT" "$NEBULA_BIN" check "$entry")

printf '[2/5] Validando fontes NML e coletando IDs determinísticos\n'
declare -A element_maps=()
for f in "${nml_files[@]}"; do
  mapfile_path="$tmp/$(printf '%s' "$f" | tr '/ ' '__').elements"
  if ! run_nml elements "$f" > "$mapfile_path" 2>&1; then
    cat "$mapfile_path" >&2
    fail COMP-004 "Falha ao analisar/emitir elementos NML: $f"
  fi
  element_maps["$f"]="$mapfile_path"
done

printf '[3/5] Validando fontes NSL e dependências transitivas\n'
for f in "${nsl_files[@]}"; do
  dep_file="$tmp/$(printf '%s' "$f" | tr '/ ' '__').dependencies"
  if ! run_nsl dependencies "$f" > "$dep_file" 2>&1; then
    cat "$dep_file" >&2
    fail DEP-001 "Falha ao resolver dependências NSL: $f"
  fi
  dep_count=0
  while IFS= read -r dependency; do
    [[ "$dependency" == NSL-DEPENDENCY\|* ]] || continue
    dependency="${dependency#NSL-DEPENDENCY|}"
    [[ "$dependency" == /* ]] || dependency="$root/$dependency"
    dependency_real="$(realpath -e "$dependency")"
    [[ "$dependency_real" == "$root/"* ]] || fail DEP-002 "Dependência NSL escapa da raiz do projeto: $dependency"
    nsl_dependency_files+=("$dependency_real")
    dep_count=$((dep_count + 1))
  done < "$dep_file"
  ((dep_count > 0)) || fail DEP-003 "NSL não informou dependências para $f"
  run_nsl check "$f" || fail COMP-005 "Falha na análise semântica NSL: $f"
done

declare -A parts_by_nml=()
declare -A viewport_by_nml=()
binding_index=0
for binding in "${bindings[@]}"; do
  IFS='|' read -r nml_file nsl_file style element_name tag reference theme width height orientation density extra <<< "$binding"
  [[ -z "${extra:-}" && -n "$nml_file" && -n "$nsl_file" && -n "$style" && -n "$element_name" && -n "$tag" && -n "$width" && -n "$height" && -n "$orientation" && -n "$density" ]] || fail PROJ-018 "Binding inválido. Esperado: nml|nsl|estilo|elemento|tag|referencia|tema|largura|altura|orientacao|densidade."
  listed "$nml_file" "${nml_files[@]}" || fail PROJ-019 "Binding referencia NML não declarada: $nml_file"
  listed "$nsl_file" "${nsl_files[@]}" || fail PROJ-020 "Binding referencia NSL não declarada: $nsl_file"
  [[ "$reference" != "" ]] || reference="-"
  [[ "$theme" != "" ]] || theme="-"
  [[ "$width" =~ ^[1-9][0-9]*$ && "$height" =~ ^[1-9][0-9]*$ && "$density" =~ ^[1-9][0-9]*$ ]] || fail PROJ-021 "Viewport e densidade devem ser inteiros positivos."

  matches=()
  while IFS='|' read -r marker id found_tag found_name; do
    [[ "$marker" == "NML-ELEMENT" ]] || continue
    if [[ "$found_name" == "$element_name" && "$found_tag" == "$tag" ]]; then matches+=("$id"); fi
  done < "${element_maps[$nml_file]}"
  (("${#matches[@]}" == 1)) || fail ID-001 "Elemento '$element_name' ($tag) deve existir exatamente uma vez em $nml_file; encontrados: ${#matches[@]}."
  element_id="${matches[0]}"
  viewport_key="$width|$height|$orientation|$density"
  if [[ -n "${viewport_by_nml[$nml_file]:-}" && "${viewport_by_nml[$nml_file]}" != "$viewport_key" ]]; then
    fail PROJ-025 "Todos os bindings de um documento NML devem usar o mesmo viewport."
  fi
  viewport_by_nml["$nml_file"]="$viewport_key"
  part="$tmp/part-$binding_index.nslir"
  printf '%s\\n' "  Compilando binding NSL $nsl_file -> $element_id ($tag/$element_name)"
  if ! run_nsl emit-ir-v2 "$nsl_file" "$style" "$element_id" "$tag" "$reference" "$theme" "$width" "$height" "$orientation" "$density" > "$part" 2>&1; then
    cat "$part" >&2
    fail COMP-006 "Falha ao gerar Style-IR v2 para $element_name."
  fi
  grep -q '^NSL-STYLE-IR|2|' "$part" || { cat "$part" >&2; fail IR-002 "NSL não produziu Style-IR v2 para $element_name."; }
  parts_by_nml["$nml_file"]="${parts_by_nml[$nml_file]:-} $part"
  binding_index=$((binding_index + 1))
done


printf '[4/5] Combinando Style-IR v2 e validando referências\n'
for f in "${nml_files[@]}"; do
  part_list="${parts_by_nml[$f]:-}"
  [[ -n "$part_list" ]] || continue
  ir_relative="${f%.nml}.nslir"
  ir_file="$output_real/$ir_relative"
  mkdir -p "$(dirname "$ir_file")"
  ir_parent="$(realpath -e "$(dirname "$ir_file")")"
  [[ "$ir_parent" == "$output_real" || "$ir_parent" == "$output_real/"* ]] || fail PROJ-023 "Caminho do artefato escapa do diretório de saída."
  [[ ! -L "$ir_file" ]] || fail PROJ-024 "Artefato de saída não pode ser link simbólico: $ir_file"
  # shellcheck disable=SC2086
  python3 "$script_dir/merge-style-ir-v2.py" --output "$ir_file" $part_list
  printf "  Validando Style-IR: %s\n" "$f"
  run_nml style-check "$f" "$ir_file" || fail ID-002 "Style-IR não corresponde à árvore NML: $f"
  IFS="|" read -r render_width render_height render_orientation render_density <<< "${viewport_by_nml[$f]}"
  preview_file="$output_real/${f%.nml}.ppm"
  mkdir -p "$(dirname "$preview_file")"
  printf "  Renderizando preview PPM: %s (%sx%s)\n" "$f" "$render_width" "$render_height"
  if ! run_nml render "$f" "$ir_file" "$render_width" "$render_height" > "$preview_file" 2> "$tmp/render.err"; then
    cat "$tmp/render.err" >&2
    head -n 20 "$preview_file" >&2
    fail COMP-007 "Falha na renderização CPU: $f"
  fi
  if ! grep -q '^P3$' "$preview_file"; then
    head -n 8 "$preview_file" >&2
    fail COMP-008 "Renderer NML não produziu PPM válido: $f"
  fi
done

printf '[5/5] Compilando lógica Nebula e montando o pacote integrado\n'
if [[ "$runtime_mode" == "integrated" ]]; then
  logic_c="$output_real/nebula_app.c"
  logic_bin="$output_real/nebula_app"
else
  logic_c="$output_real/nebula_logic.c"
  logic_bin="$output_real/nebula_logic"
fi
(cd "$root" && timeout "$NEBULA_TIMEOUT" "$NEBULA_BIN" emit-c "$entry" -o "$logic_c") || fail COMP-010 "Falha ao gerar C da entrada Nebula."
timeout "$NEBULA_TIMEOUT" "$CC" -std=c11 -O2 "$logic_c" -o "$logic_bin" -lm || fail COMP-011 "Falha ao compilar o executável de lógica Nebula."
chmod 0755 "$logic_bin"

source_root="$output_real/sources"
mkdir -p "$source_root"
cp "$manifest" "$source_root/nebula.project"
copy_source() {
  local relative="$1"
  mkdir -p "$source_root/$(dirname "$relative")"
  cp "$root/$relative" "$source_root/$relative"
}
while IFS= read -r -d '' source_file; do
  relative="${source_file#"$root"/}"
  copy_source "$relative"
done < <(find "$root" -type f \( -name '*.nbx' -o -name '*.nml' -o -name '*.nsl' \) -not -path "$output_real/*" -not -path '*/.git/*' -print0)
copy_source "$entry"
for f in "${nml_files[@]}"; do copy_source "$f"; done
for f in "${nsl_files[@]}"; do copy_source "$f"; done
for dependency in "${nsl_dependency_files[@]}"; do
  relative="${dependency#"$root"/}"
  copy_source "$relative"
done

printf '%s\n' "${nml_files[@]}" > "$tmp/nml-files.txt"
printf '%s\n' "${nsl_files[@]}" > "$tmp/nsl-files.txt"
logic_binary="$(basename "$logic_bin")"
logic_source="$(basename "$logic_c")"
python3 - "$output_real/nebula-integrated.json" "$entry" "$tmp/nml-files.txt" "$tmp/nsl-files.txt" "$runtime_mode" "$logic_binary" "$logic_source" <<'PY'
import json, sys
from pathlib import Path
target, entry, nml_file, nsl_file, runtime_mode, logic_binary, logic_source = sys.argv[1:]
read_list = lambda p: Path(p).read_text(encoding="utf-8").splitlines()
Path(target).write_text(json.dumps({
    "format": "NEBULA-NML-NSL",
    "version": "1.0.0",
    "nebula": {"entry": entry, "source": "sources/" + entry, "runtime": runtime_mode, "logic_binary": logic_binary, "logic_source": logic_source},
    "nml": read_list(nml_file),
    "nsl": read_list(nsl_file),
    "style_ir": [p.replace(".nml", ".nslir") for p in read_list(nml_file)],
    "previews": [p.replace(".nml", ".ppm") for p in read_list(nml_file)]
}, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
PY

rm -f "$output_real/nebula-integrated.tar.gz"
tar -czf "$tmp/nebula-integrated.tar.gz" -C "$output_real" .
mv "$tmp/nebula-integrated.tar.gz" "$output_real/nebula-integrated.tar.gz"
printf 'Build integrado concluído.\n'
if [[ "$runtime_mode" == "integrated" ]]; then
  printf 'Aplicação nativa integrada Nebula + NML + NSL: %s\n' "$logic_bin"
else
  printf 'Lógica nativa Nebula: %s\n' "$logic_bin"
fi
printf 'Style-IR v2 e previews NML: %s\n' "$output_real"
printf 'Pacote integrado: %s\n' "$output_real/nebula-integrated.tar.gz"
