# MarkFlow

Offline PDF to Markdown conversion

A portable document converter that transforms PDFs and images into clean Markdown format. Works entirely offline with no server requirements or installation needed.

**Free. Small. Private.** Works offline. No account, no tracking.

## Download

Get the file for your system from the [latest release](https://github.com/Manish2001bro/markflow/releases/latest):

| System | File |
|---|---|
| Windows | `…-setup.exe` |
| macOS | `….dmg` |
| Linux | `.AppImage` or `.deb` |
| Android | `….apk` |

New to this? Follow the [step-by-step install guide](INSTALL.md).

## Features

1. **PDF to Markdown** — Extracts text and structural elements from PDF files and outputs corresponding Markdown text. Preserves headings, bold, italics, and lists.
2. **Image to Markdown** — Uses embedded text extraction from image files (PNG/JPG) and converts to Markdown format.
3. **Batch Conversion** — Processes multiple files sequentially, converting each to Markdown format one at a time.

_Offline, no server requirements, no installation needed._

## Optional AI features (bring your own key)

Some features can use AI. You plug in **your own free key** (Google Gemini, Groq or OpenRouter) under **⚙ AI setup**. The key is stored only on your device and sent only to the provider you pick. See [INSTALL.md](INSTALL.md#optional-turn-on-ai-free).

## Build from source

```
cargo test -p markflow-core
npx @tauri-apps/cli@2 build
```

## For the maintainer: ads

Ads are **off** by default. All ad settings live in one file, `ui/ads.config.json`. Set `"enabled": true`, choose a provider (`house`, `custom_html`, `adsense`), fill in its IDs and enable the slots you want. No code changes needed.

License: MIT
