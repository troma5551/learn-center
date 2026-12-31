#!/usr/bin/env bash
# One-time setup. Afterwards, type: learn-center
set -e
cd "$(dirname "$(readlink -f "$0")")"
app=$(pwd)
if command -v pkg >/dev/null; then
  command -v cargo >/dev/null || pkg install -y rust
  command -v curl >/dev/null || pkg install -y curl
  command -v clang >/dev/null || pkg install -y clang make
fi
[ -f learn-center.lua ] || cp learn-center.example.lua learn-center.lua
echo "Downloading assets..."; bash scripts/assets.sh
echo "Building..."; touch src/*; cargo build --release
bin=${PREFIX:-$HOME/.local}/bin
mkdir -p "$bin"
printf '#!/usr/bin/env bash\nexec bash "%s/scripts/learn-center.sh" "$@"\n' "$app" > "$bin/learn-center"
chmod +x "$bin/learn-center"
if [ -n "$TERMUX_VERSION" ]; then
  mkdir -p "$HOME/.shortcuts"; cp "$bin/learn-center" "$HOME/.shortcuts/learn-center"
fi
echo "Done. Start with: learn-center"
