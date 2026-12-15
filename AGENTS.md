# Instructions for AI coding agents (OpenCode reads this file automatically)

You are building a tiny, fast, privacy-first cross-platform app. Read `SPEC.md` first.

## Architecture (do not change)
- `crates/core` — ALL product logic. Pure Rust library, unit-tested, no GUI, no network. Work in `src/features.rs` (add modules freely).
- `src-tauri` — thin Tauri 2 shell. One `#[tauri::command]` per feature in `src/commands.rs`; register in `src/lib.rs`.
- `ui/` — plain HTML/CSS/JS, no framework, no bundler, no remote assets.
- `ui/ads.config.json` + `ui/ads.js` — modular ad slots (leave `data-ad-slot` containers in `index.html`).
- `ui/byok.js` + `crates/core/src/ai.rs` — bring-your-own-key AI. Use `Byok.complete()` only when the spec needs AI.

## Protected (restored automatically if edited)
`.github/workflows/*`, `ui/ads.js`, `ui/byok.js`, `crates/core/src/ads.rs`, `crates/core/src/ai.rs`.

## Rules
1. Clean-room: original code and wording only. Never copy from existing projects.
2. Tiny: avoid dependencies; no OpenSSL / system libraries; must cross-compile to Windows, macOS, Linux and Android.
3. Private: no telemetry, no accounts, no network except the optional BYOK AI helper.
4. Tested: meaningful unit tests for every feature (edge cases: empty, huge, unicode, invalid).
5. Definition of done: `cargo test -p markflow-core` and `cargo check --workspace` both pass.
