#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

mode="${1:-}"

if [[ -z "$mode" ]]; then
    echo "Select simona-ui demo mode:"
    echo "  1) Full application (app)"
    echo "  2) Window inside application (window)"
    echo "  3) Pure wrapper builder without manual imgui calls (pure)"
    read -rp "> " choice
    case "$choice" in
        1|app) mode="app" ;;
        2|window) mode="window" ;;
        3|pure) mode="pure" ;;
        *)
            echo "Invalid selection: $choice" >&2
            exit 1
            ;;
    esac
fi

if [[ "$mode" == "pure" ]]; then
    exec cargo run --example pure_wrapper
fi

exec cargo run --example demo -- --mode "$mode"
