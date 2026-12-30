#!/usr/bin/env bash
# Usage: learn-center [stop]
cd "$(dirname "$0")/.." || exit 1
export PORT=${PORT:-8080}
url="http://localhost:$PORT"
if [ "$1" = stop ]; then pkill -x learncenter; exit; fi
open_browser() {
  if command -v termux-open-url >/dev/null; then termux-open-url "$url"
  elif command -v xdg-open >/dev/null; then xdg-open "$url"
  fi
}
if curl -s --noproxy '*' "$url" | grep -q 'learn-Center'; then open_browser; exit; fi
(sleep 1; open_browser) &
exec ./target/release/learncenter
