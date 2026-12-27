# Contributing to Captify

Thank you for contributing.

## Themes (`.css`)

1. Add a new `.css` file under `themes/`.
2. Define `:root` metadata (`--name`, `--author`) and color variables (`--bg`, `--surface`, `--card`, `--accent`, `--text`).
3. Add CSS rules using `var(--...)` (and optional `[color="#hex"]`, `#objectName`, or Qt class selectors).
4. Test live inside CapCut via `Settings -> Captify -> Themes -> Reload`.

## Plugins (`.js`)

1. Add a new `.js` file under `plugins/`.
2. Define `const plugin = { id, name, version, author, description, onLoad, onUnload, onRun }`.
3. Use `function(api)` syntax for full Qt 6.2.2 QV4 compatibility.
4. Keep plugins minimal and avoid spawning unexpected external processes.

## Rust Changes

Build both targets from `source/` with zero warnings:

```powershell
cargo build --release --lib
cargo build --release --bin Captify
```

Do not commit compiled binaries (`*.exe`, `*.dll`), `config.json`, `runtime/`, or `backups/`.
