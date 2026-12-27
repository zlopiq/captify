# Security

Captify is MIT-licensed and built straight from the source in this repo. There's no obfuscation, no anti-debug, and no hidden network stuff.

## Why some scanners flag `Captify.exe`

- It bundles the DLL, QML overrides, themes, and plugins inside a single exe and unpacks them into its folder.
- `captify.dll` loads into CapCut as a Qt6 generic plugin, resolves Qt symbols, overrides a few QML files, recolors UI items, and runs your `.js` plugins.
- Launching/repairing can restart `CapCut.exe` and update CapCut's shortcuts.
- It isn't code-signed yet, so brand-new builds get stricter heuristic scores on VirusTotal.

## What it does NOT do

- Doesn't ask for admin rights (`asInvoker`).
- Doesn't patch CapCut's exe or DLLs on disk.
- Doesn't add startup/registry persistence or send telemetry.
- Only talks to GitHub Releases (`api.github.com`) to check for updates and download the latest `Captify.exe` when you click Update.

## Be careful with custom plugins

`.js` plugins can call `api.exec`, `api.mkdir`, and `api.openFolder`. Only drop plugins into `plugins/` if you trust who wrote them.

## False positives

If your AV flags a release from this repo, you can report it here:

- Microsoft Defender: https://www.microsoft.com/en-us/wdsi/filesubmission
- Google Safe Browsing: https://safebrowsing.google.com/safebrowsing/report_error/
- Bitdefender: https://www.bitdefender.com/consumer/support/answer/29358/
- Avast / AVG: https://www.avast.com/false-positive-file-form.php
- Kaspersky: https://opentip.kaspersky.com/
- ESET: https://support.eset.com/en/kb141-submit-a-virus-website-or-potential-false-positive-sample-to-the-eset-lab
