#!/usr/bin/env bash
# Installs the MVM extension in Zed (Linux and macOS). Only needs cargo.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"

case "$(uname -s)" in
  Darwin) zed_data="$HOME/Library/Application Support/Zed" ;;
  *) zed_data="${XDG_DATA_HOME:-$HOME/.local/share}/zed" ;;
esac
link="$zed_data/extensions/installed/mvm"

if [ -e "$link" ] && [ ! -L "$link" ]; then
  echo "$link already exists and is not a link. Remove it first." >&2
  exit 1
fi

cargo install --locked --path "$here/lsp"
mkdir -p "$(dirname "$link")"
ln -sfn "$here" "$link"

echo "Done. Quit Zed completely and open it again."
