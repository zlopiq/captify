# Captify

Simple custom theme and plugin loader for CapCut Desktop on Windows. Drop in `.css` themes and `.js` plugins, tweak stuff right inside `Settings -> Captify`, and launch CapCut normally.

## What it does

- **Themes (`.css`)** — real CSS rules with `:root` variables, `var(--...)`, color swaps like `[color="#121212"]`, `#objectName`, and Qt class selectors.
- **Plugins (`.js`)** — actual JavaScript running inside CapCut's QML engine (`onLoad`, `onUnload`, `onRun`).
- **One exe** — `Captify.exe` handles install, launch, repair, and updates automatically. When a new release goes up, CapCut lets you know and clicking **Update** grabs the latest `Captify.exe`.
- Comes with 7 themes (Catppuccin Mocha, Crimson OLED, Emerald Matrix, Midnight Purple, Nord Frost, OLED Black Purple, Default) and 5 plugins (`compoundclipexporter`, `hide_update_popup`, `oled_enhancer`, `open_drafts`, `quick_backup`).

## Build it yourself

You need Windows 10/11 (x64), Rust (`x86_64-pc-windows-msvc`), and the Windows SDK (`rc.exe` gets picked up automatically).

```powershell
cd source
cargo build --release --lib
mkdir ..\runtime\qt_plugins\generic -Force
copy target\release\captify.dll ..\runtime\qt_plugins\generic\captify.dll -Force
cargo build --release --bin Captify
copy target\release\Captify.exe ..\Captify.exe -Force
```

## Themes (`.css`)

Put a `.css` file in `themes/` and hit **Reload** in `Settings -> Captify -> Themes`.

```css
:root {
  --name: "My Theme";
  --author: "you";
  --bg: #0f1117;
  --surface: #161a24;
  --card: #1f2533;
  --accent: #38bdf8;
  --text: #f0f9ff;
}

Window, HomePage, Editor {
  background-color: var(--bg);
  color: var(--text);
}

Panel, Sidebar, Timeline {
  background-color: var(--surface);
}

Card, Input, Button {
  background-color: var(--card);
}

PrimaryButton, ExportButton, Accent {
  background-color: var(--accent);
}
```

## Plugins (`.js`)

Put a `.js` file in `plugins/` and hit **Reload** in `Settings -> Captify -> Plugins`.

```js
const plugin = {
  id: "my_plugin",
  name: "My Plugin",
  version: "1.0.0",
  author: "you",
  description: "Logs the active project name.",
  onLoad: function(api) {
    api.log("loaded")
  },
  onUnload: function(api) {
    api.log("unloaded")
  },
  onRun: function(api) {
    var name = api.project && api.project.name ? api.project.name : "none"
    api.log("project: " + name)
  }
}
```

`api` gives you `root`, `window`, `paths`, `project`, `find(matcher)`, `cmd(name)`, `log(msg)`, `hideClass(name)`, `mapColor(from, to)`, `mapColors(obj)`, `openFolder(path)`, `mkdir(path)`, `exec(prog, args)`, `triggerCce(opts)`, and `setExportInterceptor(enabled)`.

## Why VirusTotal might flag it

`Captify.exe` isn't code-signed and it loads a Qt plugin into CapCut, so some AV scanners throw generic heuristic warnings. Everything it runs is right here in this repo with no obfuscation. See [SECURITY.md](SECURITY.md) if you want the full breakdown or false-positive submission links.

## License

MIT — see [LICENSE](LICENSE).
