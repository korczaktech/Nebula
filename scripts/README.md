# Scripts de distribuição

O instalador e o desinstalador suportam Linux x86_64.

Instalação da versão mais recente:

```bash
bash scripts/install.sh
```

Instalação de uma versão específica:

```bash
NEBULA_VERSION=v0.2.0 bash scripts/install.sh
```

Destino alternativo:

```bash
NEBULA_INSTALL_DIR="$HOME/.local/bin" bash scripts/install.sh
```

Remoção:

```bash
bash scripts/uninstall.sh
```

Os releases são gerados pelo workflow `.github/workflows/release.yml` quando uma tag `v*` é publicada. O pacote contém o executável; os scripts também ficam disponíveis no repositório.
