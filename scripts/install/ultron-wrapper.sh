#!/usr/bin/env bash
# ultron-wrapper.sh — symlinked to ~/.local/bin/ultron.
# Activates the existing ~/.openjarvis virtual environment for compatibility.

OPENJARVIS_HOME="${OPENJARVIS_HOME:-$HOME/.openjarvis}"
VENV="$OPENJARVIS_HOME/.venv"

if [[ ! -d "$VENV" ]]; then
    echo "ultron: virtual environment not found at $VENV" >&2
    echo "Run scripts/install/install.sh from a complete ULTRON source checkout." >&2
    exit 1
fi

exec "$VENV/bin/ultron" "$@"
