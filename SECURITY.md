# Security Policy & Antivirus Transparency

Captify is open-source software licensed under the MIT License. All release binaries built by GitHub Actions are compiled directly from this repository's public source code without obfuscation or evasion tricks.

## Why Antivirus Scanners May Flag `Captify.exe`

Heuristic and ML-based scanners sometimes flag unsigned loaders like Captify because of normal functionality required to mod a desktop Qt6 application:

1. **Self-extracting resource bundle:** `Captify.exe` embeds a zlib-compressed bundle containing `captify.dll`, QML overrides, `.css` themes, and `.js` plugins, unpacking them to its install directory on launch.
2. **Qt6 in-process plugin runtime:** CapCut loads `captify.dll` as a Qt generic plugin. The DLL resolves Qt6 symbols at runtime with `GetProcAddress`, installs a `QQmlAbstractUrlInterceptor` to load local QML overrides, walks the Qt/QML object tree to apply CSS rules and theme colors, and runs user-enabled `.js` plugins.
3. **Process & window control:** Launching/repairing may restart `CapCut.exe`, create Desktop/Start Menu shortcuts, or send window messages (`PostMessageW`) for UI integration.
4. **Unsigned binary with low prevalence:** Without a commercial Authenticode certificate or widespread download history, brand-new executables receive stricter ML scoring.

## What Captify Does Not Do

- Does not request Administrator elevation (`asInvoker` manifest).
- Does not modify system files, registry autorun persistence, or CapCut binaries on disk.
- Does not collect telemetry or make hidden network requests.
- Does not contain obfuscation, anti-debugging, or AV bypass code.

## Only Run Plugins You Trust

Custom `.js` plugins in `plugins/` run inside CapCut and have access to bridge helpers including `api.exec`, `api.mkdir`, and `api.openFolder`. Only install `.js` plugins from sources you trust and have reviewed.

## Reporting False Positives

If an antivirus flags an official release built from this repo, verify its hash against `SHA256SUMS.txt` first, then submit the file as a false positive:

- Microsoft Defender: https://www.microsoft.com/en-us/wdsi/filesubmission
- Google Safe Browsing / Chrome: https://safebrowsing.google.com/safebrowsing/report_error/
- Bitdefender: https://www.bitdefender.com/consumer/support/answer/29358/
- Avast / AVG: https://www.avast.com/false-positive-file-form.php
- Kaspersky: https://opentip.kaspersky.com/
- ESET: https://support.eset.com/en/kb141-submit-a-virus-website-or-potential-false-positive-sample-to-the-eset-lab

## Reporting Security Vulnerabilities

Please open a private security advisory on GitHub rather than filing a public issue with exploit details.
