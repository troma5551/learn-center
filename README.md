# learn-Center

A small, offline lesson library that runs on your own device (Termux or Linux) and opens in the browser.

## Features
- Write lessons in the browser with a live preview
- Code highlighting, math, chemistry, highlight boxes and SVG drawings
- A quiet reading view, favorites, notes, reordering
- Export and import subjects to share them
- Settings page and a Lua config (`learn-center.lua`)
- English, Arabic, French and Spanish interface

## Install
```bash
bash install.sh   # needs internet once
learn-center      # start and open the browser
learn-center stop
```

## Structure
| Path | Contents |
|---|---|
| `src/` | Rust server: `main.rs`, `pages.rs`, `api.rs`, `library.rs`, `util.rs` |
| `static/css`, `static/js` | Design and browser code |
| `lessons/<subject>/*.md` | Your lessons |
| `scripts/` | Launcher and asset downloader |

Deleted items are kept in `lessons/.trash`. The server listens on this device only.

KaTeX, highlight.js and the fonts are downloaded during installation and keep their own licenses.

## License
MIT
