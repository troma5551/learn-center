# learn-Center

A small, offline lesson library that runs on your own device (Termux or Linux) and opens in the browser.

## Features
- Create, edit, preview, import and delete lessons in the browser
- Markdown with code highlighting, math, chemistry and highlight boxes
- Six themes, several color sets, custom fonts, reading settings
- Interface in English, Arabic, French and Spanish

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
