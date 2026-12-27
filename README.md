# Captify

Open-source custom theme (`.css`) and plugin (`.js`) loader for CapCut Desktop on Windows. Built in Rust with a native Direct2D installer/launcher and a Qt6 generic plugin runtime.

## Features

- **Real `.css` themes** with `:root` variables, `var(--...)` resolution, role selectors (`Window`, `Panel`, `Card`, `Accent`), exact color swaps (`[color="#121212"]`), `#objectName` rules, and Qt/QML class selectors.
- **Executable `.js` plugins** running inside CapCut's Qt6 QML JS engine with `onLoad(api)`, `onUnload(api)`, and `onRun(api)` lifecycle hooks.
- **Native integration** inside CapCut's `Settings -> Captify` tab with separate `Themes` and `Plugins` sub-tabs.
- **Bundled themes**: Default, Catppuccin Mocha, Crimson OLED, Emerald Matrix, Midnight Purple, Nord Frost, OLED Black Purple.
- **Bundled plugins**: `compoundclipexporter.js`, `hide_update_popup.js`, `oled_enhancer.js`, `open_drafts.js`, `quick_backup.js`.
- **Single-file Windows loader** (`Captify.exe`) with install, launch, update, and repair actions.

## Building from Source

Requirements:
- Windows 10/11 (x64)
- Rust toolchain (`x86_64-pc-windows-msvc`)
- Windows 10/11 SDK (`rc.exe` is used automatically to embed PE version info, icon, and manifest)

```powershell
cd source
cargo build --release --lib
mkdir ..\runtime\qt_plugins\generic -Force
copy target\release\captify.dll ..\runtime\qt_plugins\generic\captify.dll -Force
cargo build --release --bin Captify
copy target\release\Captify.exe ..\Captify.exe -Force
```

Every GitHub Release built via Actions also publishes `SHA256SUMS.txt` so you can verify downloaded binaries against the exact public workflow run:

```powershell
Get-FileHash .\Captify.exe -Algorithm SHA256
```

## Custom Themes (`.css`)

Drop a `.css` file into `themes/` and click **Reload** in `Settings -> Captify -> Themes`.

```css
:root {
  --name: "My Theme";
  --author: "You";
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

[color="#121212"] {
  color: #000000;
}
```

## Custom Plugins (`.js`)

Drop a `.js` file into `plugins/` and click **Reload** in `Settings -> Captify -> Plugins`.

```js
const plugin = {
  id: "my_plugin",
  name: "My Plugin",
  version: "1.0.0",
  author: "You",
  description: "Logs the active CapCut project name.",
  onLoad: function(api) {
    api.log("Loaded my_plugin")
  },
  onUnload: function(api) {
    api.log("Unloaded my_plugin")
  },
  onRun: function(api) {
    var name = api.project && api.project.name ? api.project.name : "none"
    api.log("Active project: " + name)
  }
}
```

Available `api` members:
- `api.root`, `api.window`
- `api.paths` (`base`, `drafts`, `exports`, `backups`, `themes`, `plugins`, `decryptExe`)
- `api.project` (`name`, `dir`, `durationSec`)
- `api.find(matcher)` (class/objectName substring, `#objectName`, or predicate function)
- `api.cmd(name)` (invokes CapCut commands in the Editor)
- `api.log(msg)`
- `api.hideClass(className)`
- `api.mapColor(fromHex, toHex)`, `api.mapColors(obj)`
- `api.openFolder(path)`, `api.mkdir(path)`, `api.exec(program, args)`
- `api.triggerCce(opts)`, `api.setExportInterceptor(enabled)`

## Antivirus / VirusTotal False Positives

Unsigned open-source UI loaders for desktop apps frequently trigger generic heuristic detections on VirusTotal. Captify does **not** use obfuscation, packing evasion, or anti-analysis techniques. See [SECURITY.md](SECURITY.md) for a full explanation of why heuristics trigger, how to audit the source, and how to submit false-positive reports to vendors.

## Repository Layout

- `source/` — Rust source for `captify.dll` (Qt6 plugin runtime) and `Captify.exe` (Direct2D loader), plus PE assets (`assets/`)
- `overrides/` — QML overrides loaded via `QQmlAbstractUrlInterceptor`
- `themes/` — Built-in `.css` themes
- `plugins/` — Built-in `.js` plugins
- `.github/workflows/` — Reproducible CI and Release build workflows

## License

MIT — see [LICENSE](LICENSE).
