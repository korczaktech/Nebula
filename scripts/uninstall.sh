#!/usr/bin/env bash
set -euo pipefail

diretorio_instalacao="${NEBULA_INSTALL_DIR:-$HOME/.local/bin}"
executavel="$diretorio_instalacao/nebula"

if [[ -f "$executavel" ]]; then
    rm "$executavel"
    printf 'Nebula removido de: %s\n' "$executavel"
else
    printf 'Nenhuma instalacao encontrada em: %s\n' "$executavel"
fi
