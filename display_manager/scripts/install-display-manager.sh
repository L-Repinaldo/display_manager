
#!/usr/bin/env bash

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

TEMPLATE="$PROJECT_ROOT/templates/display-manager.lua"

CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
TARGET_DIR="$CONFIG_HOME/hypr/scripts"
TARGET="$TARGET_DIR/display-manager.lua"

if [[ ! -f "$TEMPLATE" ]]; then
    echo "Erro: template não encontrado: $TEMPLATE" >&2
    exit 1
fi

mkdir -p "$TARGET_DIR"

if [[ -f "$TARGET" ]]; then
    echo "A configuração já existe: $TARGET"
    echo "Nenhum arquivo foi sobrescrito."
    exit 0
fi

install -m 644 "$TEMPLATE" "$TARGET"

echo "Display Manager configurado em:"
echo "$TARGET"
