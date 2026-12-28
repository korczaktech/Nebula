#!/usr/bin/env bash
set -Eeuo pipefail
repo_root="$(cd "$(dirname "$0")/../.." && pwd -P)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/project/src/ui" "$tmp/project/src/styles"
printf 'funcao principal() -> i32: { retornar 0; };\n' > "$tmp/project/src/main.nbx"
printf 'publico funcao codigo() -> i32: { retornar 0; };\n' > "$tmp/project/src/utilitarios.nbx"
printf 'nml raiz(aplicacao): { botao(salvar): { texto: "Salvar"; }; };\n' > "$tmp/project/src/ui/app.nml"
printf 'nml componente(cabecalho): {};\n' > "$tmp/project/src/ui/components.nml"
printf 'tema escuro: {};\n' > "$tmp/project/src/styles/theme.nsl"
printf 'tokens(base): {};\n' > "$tmp/project/src/styles/base.nsl"
cat > "$tmp/project/nebula.project" <<'EOF'
format=nebula-project-v1
entry=src/main.nbx
nml=src/ui/app.nml
nsl=src/styles/theme.nsl
style_ir=2
output=build
binding=src/ui/app.nml|src/styles/theme.nsl|botao_primario|salvar|botao||escuro|1280|720|paisagem|1
EOF
cat > "$tmp/bin/nebula" <<'EOF'
#!/usr/bin/env bash
if [[ "$1" == "check" ]]; then exit 0; fi
if [[ "$1" == "emit-c" ]]; then
  shift
  source_file="$1"
  shift
  output=""
  while [[ $# -gt 0 ]]; do
    if [[ "$1" == "-o" ]]; then output="$2"; shift 2; else shift; fi
  done
  [[ -n "$source_file" && -n "$output" ]] || exit 89
  printf 'int main(void) { return 0; }\n' > "$output"
  exit 0
fi
echo "nebula: comando inesperado $*" >&2
exit 90
EOF
cat > "$tmp/bin/nml" <<'EOF'
#!/usr/bin/env bash
case "$1" in
  elements) printf 'NML-ELEMENT|2|botao|salvar\n' ;;
  style-check) test -s "$3" ;;
  render) printf 'P3\n1 1\n255\n49 87 213\n' ;;
  *) exit 91 ;;
esac
EOF
cat > "$tmp/bin/nsl" <<'EOF'
#!/usr/bin/env bash
case "$1" in
  dependencies) printf 'NSL-DEPENDENCY|%s\n' "${FAKE_NSL_DEPENDENCY_PATH:-$PWD/$2}" ;;
  check) exit 0 ;;
  emit-ir-v2)
    id="$4"
    printf 'NSL-STYLE-IR|2|1|1\nN|1|%s|botao|salvar|0|1\nP|1|cor_fundo|texto|#223344|0|teste|1\nX|END|0\n' "$id"
    ;;
  *) exit 92 ;;
esac
EOF
chmod +x "$tmp/bin/"*
export NEBULA_BIN="$tmp/bin/nebula"
export NML_BIN="$tmp/bin/nml"
export NSL_BIN="$tmp/bin/nsl"
FAKE_NSL_DEPENDENCY_PATH="$tmp/project/src/styles/base.nsl" bash "$repo_root/tools/nebula-integrate.sh" "$tmp/project/nebula.project"
test -s "$tmp/project/build/src/ui/app.nslir"
test -s "$tmp/project/build/src/ui/app.ppm"
grep -Fxq 'P3' "$tmp/project/build/src/ui/app.ppm"
grep -q '^NSL-STYLE-IR|2|1|1$' "$tmp/project/build/src/ui/app.nslir"
grep -q '^N|1|2|' "$tmp/project/build/src/ui/app.nslir"
test -x "$tmp/project/build/nebula_logic"
"$tmp/project/build/nebula_logic"
test -s "$tmp/project/build/nebula_logic.c"
test -s "$tmp/project/build/nebula-integrated.tar.gz"
tar -tzf "$tmp/project/build/nebula-integrated.tar.gz" > "$tmp/package-contents.txt"
grep -Fq './nebula_logic' "$tmp/package-contents.txt"
grep -Fq './src/ui/app.ppm' "$tmp/package-contents.txt"
grep -Fq './sources/nebula.project' "$tmp/package-contents.txt"
grep -Fq './sources/src/main.nbx' "$tmp/package-contents.txt"
grep -Fq './sources/src/utilitarios.nbx' "$tmp/package-contents.txt"
grep -Fq './sources/src/ui/components.nml' "$tmp/package-contents.txt"
grep -Fq './sources/src/styles/base.nsl' "$tmp/package-contents.txt"

# Rejeita diretório de saída que atravessa symlink para fora da raiz.
mkdir -p "$tmp/outside"
ln -s "$tmp/outside" "$tmp/project/escape"
sed 's#output=build#output=escape/subdir#' "$tmp/project/nebula.project" > "$tmp/project/invalid-output.project"
if bash "$repo_root/tools/nebula-integrate.sh" "$tmp/project/invalid-output.project" >/dev/null 2>&1; then
  echo "ERRO: diretório de saída externo foi aceito" >&2
  exit 1
fi

# Rejeita manifesto cujo destino real está fora da raiz.
cp "$tmp/project/nebula.project" "$tmp/outside/external.project"
ln -s "$tmp/outside/external.project" "$tmp/project/external.project"
if bash "$repo_root/tools/nebula-integrate.sh" "$tmp/project/external.project" >/dev/null 2>&1; then
  echo "ERRO: manifesto externo foi aceito" >&2
  exit 1
fi

# Rejeita caminho de fonte fora da raiz.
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

# Rejeita dependência NSL resolvida fora da raiz do projeto.
touch "$tmp/outside/external.nsl"
if FAKE_NSL_DEPENDENCY_PATH="$tmp/outside/external.nsl" bash "$repo_root/tools/nebula-integrate.sh" "$tmp/project/nebula.project" >/dev/null 2>&1; then
  echo "ERRO: dependência NSL externa foi aceita" >&2
  exit 1
fi

# Rejeita binding que não aponta para um elemento único.
sed 's#|salvar|#|inexistente|#' "$tmp/project/nebula.project" > "$tmp/project/invalid-binding.project"
if bash "$repo_root/tools/nebula-integrate.sh" "$tmp/project/invalid-binding.project" >/dev/null 2>&1; then
  echo "ERRO: binding sem elemento foi aceito" >&2
  exit 1
fi


# Runtime integrado: injeta os módulos NML/NSL, compila um único binário e limpa a árvore do projeto.
mkdir -p "$tmp/nml-source" "$tmp/nsl-source"
printf 'publico funcao nml_stub() -> i32: { retornar 0; };\\n' > "$tmp/nml-source/main.nbx"
printf 'importar nml_main(nml_stub);\\npublico estrutura NmlIntegratedFrameResult: {};\\n' > "$tmp/nml-source/nml_integrated_runtime.nbx"
printf 'publico estrutura NslRuntimeStyleResult: {};\\n' > "$tmp/nsl-source/nsl_runtime.nbx"
printf 'publico estrutura NslStub: {};\\n' > "$tmp/nsl-source/nsl_ast.nbx"
printf 'importar nml_integrated_runtime(NmlIntegratedFrameResult);\\nimportar nsl_runtime(NslRuntimeStyleResult);\\nfuncao principal() -> i32: { retornar 0; };\\n' > "$tmp/project/src/integrated.nbx"
cat > "$tmp/project/integrated.project" <<'EOF'
format=nebula-project-v1
entry=src/integrated.nbx
nml=src/ui/app.nml
nsl=src/styles/theme.nsl
style_ir=2
output=build-integrated
runtime=integrated
binding=src/ui/app.nml|src/styles/theme.nsl|botao_primario|salvar|botao||escuro|1280|720|paisagem|1
EOF
NML_SOURCE_DIR="$tmp/nml-source" NSL_SOURCE_DIR="$tmp/nsl-source" \
  bash "$repo_root/tools/nebula-integrate.sh" "$tmp/project/integrated.project"
test -x "$tmp/project/build-integrated/nebula_app"
"$tmp/project/build-integrated/nebula_app"
test -s "$tmp/project/build-integrated/nebula_app.c"
test ! -e "$tmp/project/src/nml_main.nbx"
test ! -e "$tmp/project/src/nml_integrated_runtime.nbx"
test ! -e "$tmp/project/src/nsl_runtime.nbx"
grep -q '"runtime": "integrated"' "$tmp/project/build-integrated/nebula-integrated.json"
tar -tzf "$tmp/project/build-integrated/nebula-integrated.tar.gz" > "$tmp/integrated-package-contents.txt"
grep -Fq './nebula_app' "$tmp/integrated-package-contents.txt"
grep -Fq './sources/src/nml_main.nbx' "$tmp/integrated-package-contents.txt"
grep -Fq './sources/src/nml_integrated_runtime.nbx' "$tmp/integrated-package-contents.txt"
grep -Fq './sources/src/nsl_runtime.nbx' "$tmp/integrated-package-contents.txt"

echo "INTEGRACAO_DRIVER_TESTS_OK"
