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
    url="https://github.com/$repositorio/releases/latest/download/$pacote"
else
    url="https://github.com/$repositorio/releases/download/$versao/$pacote"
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

temporario="$(mktemp -d)"
trap 'rm -rf "$temporario"' EXIT

if [[ "$comando_download" == "curl" ]]; then
    curl --fail --location --silent --show-error "$url" --output "$temporario/$pacote"
else
    wget --quiet "$url" --output-document="$temporario/$pacote"
fi

tar -xzf "$temporario/$pacote" -C "$temporario"
test -s "$temporario/nebula/nebula"
install -d "$diretorio_instalacao"
install -m 0755 "$temporario/nebula/nebula" "$diretorio_instalacao/nebula"

"$diretorio_instalacao/nebula" version
printf '\nNebula instalado em: %s/nebula\n' "$diretorio_instalacao"
case ":$PATH:" in
    *":$diretorio_instalacao:"*) ;;
    *)
        printf 'Adicione este diretorio ao PATH: %s\n' "$diretorio_instalacao"
        ;;
esac
