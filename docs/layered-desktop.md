# OpenBone layered desktop prototype R01d

This is the open desktop pet foundation, not the private social/game product.

## Authoring and runtime

- The 384 × 384 registered raster layers in apps/desktop/public/rigs/mochi are the actual runtime source. Five separately authored standing views (front, front-left, left, back-left, back) are mirrored to eight directions; sleep-left is an independent drawing and skeleton.
- Each view declares crop origin, size, pivot, parent bone, draw order and outfit attachments. The render stage applies a unified outside silhouette. Layers overlap slightly at joints; the initial animation range is intentionally small to avoid visible seams.
- The sample uses two headwear and neckwear choices, each independently optional. The nine combinations preserve the active skeleton; back views occlude the glasses.
- Editable, self-contained OpenBone documents with embedded PNG data are in art/2d/openbone. Regenerate with npm run export-rig. Registered pre-cut source PNGs and the Python layer authoring tool are in art/2d/layer-authoring. Run the authoring script in a disposable copy with Pillow, NumPy and SciPy installed. The shipped runtime pack is authoritative.
- OpenBone 0.5.0 is pinned. The data-only loader does not run character scripts. This sample's two-outfit contract is a prototype, not a finished general MOD browser, user-facing import UI or official store.
- Nine standing clips are authored; lie/sleep use the supplied rest art. For unimplemented actions the original sprites remain the fallback when no outfit is equipped; with outfits equipped the layered character holds a neutral pose rather than discarding clothes.

## Evidence

- Six documents passed OpenBone validation. Each view verifies independent head/neck swaps, unchanged base pose, correct rear occlusion and actual animated vertices.
- 23 browser render cases passed for directions, mirror, outfit pairs, mixed outfits, walk phases, paw, blink and sleep. The contact sheet is assembled from the actual canvas captures, not a concept drawing. See docs/evidence.
- Windows x64: embedded Tauri build and --smoke with painted OpenBone pixels exited 0. This is not human interactive approval or a performance benchmark.
- macOS/Linux compile workflow is manual; graphical desktop/input acceptance requires actual devices. No claim of a completed commercial store or gameplay.
