# Realtime desktop renderer

Mochi's desktop host and its character renderer are deliberately separate. The
Rust core consumes local pointer position/button state and produces only named
actions, direction, and phase. Tauri 2 manages the transparent click-through
window and tray. Three.js renders a locally bundled GLB through WebGL, with a
flat sticker contour. The app neither records nor transmits users' input.

## Run from source

Requirements: Node.js 22+, stable Rust, and the platform's Tauri dependencies
(see https://v2.tauri.app/start/prerequisites/). Windows needs the MSVC
toolchain and WebView2. macOS global mouse state needs user-granted system
Accessibility permission. Linux cursor monitoring currently targets X11;
Wayland is intentionally unsupported rather than bypassing the compositor.

    cd apps/desktop
    npm ci
    npm run check-model
    npm run build
    cargo build --manifest-path src-tauri/Cargo.toml --locked --features custom-protocol

Run the resulting mochi-desktop executable. The default overlay is 96 logical
pixels; the tray selects 64/96/128, visibility, 3D/2D and coat. The orange PNG
pack stays available in compatibility mode.

The host has a local bounded --smoke check: it launches with its overlay hidden,
does not poll actual pointer input, and requires a frontend receipt from a
nonempty WebGL framebuffer before exiting. This proves initialization and
actual rendering, not manual mouse interaction or display-driver parity.

## Asset contract

- GLB 2.0, Y-up, +Z forward, meaningful animation clips, one named skeleton.
- Authoring BLEND and texture files remain editable; export to GLB for runtime.
- Use the accepted R05d silhouette and face, painterly flat materials, and
  external visual outline applied in the renderer. No competitor asset files.
- Required clip names: idle, walk, run, sit, load, lie, sleep, wake, left, right,
  both, fall, purr, stretch, meow, roll. Clip coverage can be incremental.
- Unsupported or missing clips show their approved 2D alternative, never a
  deceptive idle animation with a different name. Orange and other unsupported
  3D coats also fall back.
- scripts/check-glb.mjs reports actual changing channels and missing actions,
  while the Windows smoke asserts actual painted pixels. These are technical
  gates, not human art or gameplay approval.

## Build gates

The manual-only .github/workflows/desktop-compile.yml checks Linux and macOS.
A green compile by itself does not prove transparent overlay behavior,
Wayland support, manual click-through, signed packaging, or Mac App Store
eligibility. The existing Windows C# compatibility reference remains available.

No marketplace, payments, accounts, cloud telemetry, Joi control or commercial
backend are included in this public repo.

### R06 prototype receipt

The R06 authored asset contains 50 joints, 69,782 triangles and 18 mesh objects.
The runtime version includes seven changing clips and one distinct held lying
pose. The following are intentionally absent from the 3D asset: load, wake, both,
fall, purr, stretch, meow, roll. The two missing-action samples fall and roll
were verified through real Canvas2D fallback in the browser. The standing form
requires a +45-degree heading calibration; lying compensates by +0.16 radians.
Cross-form blends are deliberately disabled until authored transitions exist.

Blender exported the standing mesh's real ink as COLOR_1 and a default white
COLOR_0. scripts/normalize-export.mjs corrects that named mesh's attribute
mapping without touching skin, indices, texture or animation buffer bytes.
The model check rejects a missing/white standing ink attribute.
