# Popurrs

Cross-platform desktop cursor pet built with Rust, Tauri 2, and a WebGL2 3D Smooth-Min SDF renderer.

## Download

Grab the latest prebuilt installers from the [Releases](https://github.com/Beritwu/popurrs/releases/latest) page:

- **Windows (x64)**: `Popurrs_0.1.0_x64-setup.exe` (NSIS) or `Popurrs_0.1.0_x64_en-US.msi` (MSI)
- **macOS (Apple Silicon / `macos-15`)**: `.dmg`
- **Linux (x64 / X11)**: `.deb` or `.AppImage`
- Checksums for all packages are included in `SHA256SUMS.txt`.

## Features

- Real-time WebGL2 3D Smooth-Min SDF cat renderer with 2x SSAA, smooth Catmull-Rom tail, 5 distinct coats (`black`, `orange`, `tuxedo`, `white`, `calico`), 10 mix-and-match expressions, customizable eye colors (including heterochromia), and 5-slot 3D outfits with dynamic cloth physics.
- Pure Rust state machine (`crates/popurrs-core`) handling 4-beat walk, rotary gallop run, clicks, drag stretch, scroll roll, shake purr/fall, volume meow, load spinner, autonomous idle grooming, and idle/sleep transitions.
- Interactive toys via right-hold + scroll wheel selector: chasing laser dot with crouch-and-pounce, and dried fish feeding with sniffing, starry-eyed drool, crunching bites, and 6-stage face-wash grooming.
- Focus mode & window peek with damped spring gaze tracking, per-monitor DPI scaling, borderless/F11 fullscreen detection, and sleep/hibernate resume recovery.
- Built-in Chinese control panel and interactive desk-mat playground (tray icon or `--panel`), with local settings persistence and optional autostart.
- Bundled procedural sound effects (`assets/*.wav`) with per-category toggles.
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
