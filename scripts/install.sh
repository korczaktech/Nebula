#!/usr/bin/env bash
set -euo pipefail

repositorio="korczaktech/Nebula"
versao="${NEBULA_VERSION:-latest}"
diretorio_instalacao="${NEBULA_INSTALL_DIR:-$HOME/.local/bin}"
sistema="$(uname -s)"
arquitetura="$(uname -m)"

if [[ "$sistema" != "Linux" ]]; then
    printf 'Este pacote automatico suporta Linux. Sistema detectado: %s\n' "$sistema" >&2
    exit 1
fi

case "$arquitetura" in
    x86_64|amd64) pacote="nebula-linux-x86_64.tar.gz" ;;
    *)
        printf 'Arquitetura nao suportada: %s\n' "$arquitetura" >&2
        exit 1
        ;;
esac

if [[ "$versao" == "latest" ]]; then
    base_url="https://github.com/$repositorio/releases/latest/download"
else
    base_url="https://github.com/$repositorio/releases/download/$versao"
fi

comando_download=""
if command -v curl >/dev/null 2>&1; then
    comando_download="curl"
elif command -v wget >/dev/null 2>&1; then
    comando_download="wget"
else
    printf 'Instale curl ou wget para continuar.\n' >&2
    exit 1
fi

baixar() {
    local url="$1"
    local destino="$2"
    if [[ "$comando_download" == "curl" ]]; then
        curl --fail --location --silent --show-error "$url" --output "$destino"
    else
        wget --quiet "$url" --output-document="$destino"
    fi
}

temporario="$(mktemp -d)"
trap 'rm -rf "$temporario"' EXIT

baixar "$base_url/$pacote" "$temporario/$pacote"
baixar "$base_url/SHA256SUMS" "$temporario/SHA256SUMS"
grep -F "  $pacote" "$temporario/SHA256SUMS" | (cd "$temporario" && sha256sum --check --status -)

tar -xzf "$temporario/$pacote" -C "$temporario"
test -s "$temporario/nebula/nebula"
install -d "$diretorio_instalacao"
install -m 0755 "$temporario/nebula/nebula" "$diretorio_instalacao/nebula"

"$diretorio_instalacao/nebula" version

linha_path="export PATH=\"$diretorio_instalacao:\$PATH\""
for arquivo in "$HOME/.profile" "$HOME/.bashrc" "$HOME/.zshrc"; do
    if [[ -f "$arquivo" ]] && grep -Fqx "$linha_path" "$arquivo"; then
        continue
    fi
    printf '\n%s\n' "$linha_path" >> "$arquivo"
done

printf '\nNebula instalado em: %s/nebula\n' "$diretorio_instalacao"
case ":$PATH:" in
    *":$diretorio_instalacao:"*)
        printf 'O comando nebula ja esta disponivel no PATH desta sessao.\n'
        ;;
    *)
        printf 'O PATH foi configurado. Abra um novo terminal para usar nebula.\n'
        ;;
esac
