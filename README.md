# Mochi Cursor

Cross-platform desktop cursor pet built with Rust, Tauri 2, OpenBone, and Canvas2D.

## Features

- Layered 2D skeletal animation with 8-direction movement, rest pose, and mix-and-match headwear/neckwear outfits.
- Pure Rust state machine (`crates/mochi-core`) handling movement, clicks, drag, scroll, shake, and idle transitions.
- 2D frame-by-frame sprite pack fallback (`packs/black`, `packs/orange`) and bundled sound effects (`assets/`).
- Local-only runtime: no network requests, no keyboard hooks, no executable scripts in character packs.

## Build

Requires Node.js 22+, Rust stable (MSVC toolchain recommended on Windows), and [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
cargo test --locked --manifest-path crates/mochi-core/Cargo.toml

cd apps/desktop
npm ci
npm run check-rig
npm run build
cargo build --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol
```

Run `mochi-desktop` to start the tray app, or pass `--smoke` to run an automated render check.

## License

Code is licensed under the [MIT License](LICENSE). Bundled example art and sound assets are licensed under CC BY 4.0 (see [ASSETS-LICENSE.md](ASSETS-LICENSE.md)).
