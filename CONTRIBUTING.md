# Contributing

PRs for themes, plugins, or fixes are welcome.

- **Themes:** drop a `.css` file in `themes/` with `:root` vars and selector rules.
- **Plugins:** drop a `.js` file in `plugins/` using `function(api)` syntax so Qt 6.2.2 QV4 runs it cleanly.
- **Rust:** make sure `cargo build --release --lib` and `cargo build --release --bin Captify` both build cleanly in `source/`. Don't commit built `.exe`/`.dll` files, `config.json`, `runtime/`, or `backups/`.
