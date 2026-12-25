# Popurrs

Cross-platform desktop cursor pet built with Rust, Tauri 2, and a WebGL2 3D Smooth-Min SDF renderer.

## Features

- Real-time WebGL2 3D Smooth-Min SDF cat renderer with 2x SSAA, smooth Catmull-Rom tail, 5 coats (`black`, `orange`, `tuxedo`, `white`, `calico`), and mix-and-match 3D headwear/neckwear outfits.
- Pure Rust state machine (`crates/popurrs-core`) handling spring-chase movement, clicks, drag stretch, scroll roll, shake purr/fall, volume meow, load spinner, and idle/sleep transitions.
- Built-in Chinese control panel and interactive desk-mat playground (opened from the tray icon or `--panel`), with local settings persistence and optional autostart.
- Bundled procedural sound effects (`assets/*.wav`).
- Local-only runtime: no network requests, no keyboard hooks, no system volume writes.

## Build

Requires Node.js 22+, Rust stable (MSVC toolchain recommended on Windows), and [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
cargo test --locked --manifest-path crates/popurrs-core/Cargo.toml

cd apps/desktop
npm ci
npm run build
cargo build --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol
```

Run `popurrs-desktop` to start the tray app, pass `--panel` to open the control panel on launch, or pass `--smoke` for an automated render check.

## License

Code is licensed under the [MIT License](LICENSE). Bundled sound and icon assets are licensed under CC BY 4.0 (see [ASSETS-LICENSE.md](ASSETS-LICENSE.md)).
