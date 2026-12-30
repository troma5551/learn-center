#!/usr/bin/env bash
# Downloads KaTeX, highlight.js and fonts once, so the app works offline.
set -e
cd "$(dirname "$0")/.."
mkdir -p static/katex static/hljs static/fonts/custom
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
fetch() { rm -rf "$tmp/package"; curl -fsSL "https://registry.npmjs.org/$1/-/${1##*/}-$2.tgz" | tar -xz -C "$tmp"; }
if [ ! -s static/katex/mhchem.min.js ]; then
  fetch katex 0.16.11; d="$tmp/package/dist"
  cp -r "$d/katex.min.css" "$d/katex.min.js" "$d/fonts" "$d/contrib/mhchem.min.js" static/katex/
fi
if [ ! -s static/hljs/github-dark.min.css ]; then
  fetch @highlightjs/cdn-assets 11.10.0
  cp "$tmp/package/highlight.min.js" "$tmp/package/styles/github-dark.min.css" static/hljs/
fi
for f in inter lora merriweather atkinson-hyperlegible jetbrains-mono fira-code cairo:arabic noto-naskh-arabic:arabic; do
  name=${f%:*}; set=latin; [[ $f == *:arabic ]] && set=arabic
  [ -s "static/fonts/$name-700.woff2" ] && continue
  fetch "@fontsource/$name" 5.1.0
  for w in 400 700; do cp "$tmp/package/files/$name-$set-$w-normal.woff2" "static/fonts/$name-$w.woff2"; done
done
