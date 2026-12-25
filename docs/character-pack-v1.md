# Character Pack v1 — 2D compatibility assets

Place a pack in packs/<pack-id>/ and restart the native reference client.
The official Tauri 2 front end will retain compatibility with this data contract.

Required manifest fields:
- formatVersion: integer 1
- id: lowercase ASCII letters, digits and hyphen; equals folder name
- displayName: display string
- author, version, license: non-empty strings
- frames: mapping of canonical keys to pack-relative PNG files

Example: packs/black/manifest.json. See the shared Rust core frame_key and
the Windows PackCatalog.RequiredKeys for exact semantic requirements. Direction
indices in order NW, N, NE, W, E, SW, S, SE, and d0-0 / d0-1 etc for
the two-key direction views. SW/SE use the same 8-key walk/run sprite strips,
mirrored for SE. Non-directional examples: blink-0 through blink-3,
left-0 through left-3, wake-0 through wake-3, sleep and idle.

Pack data is local; no executable code, external URLs, paths outside the pack,
symbolic links, or scripts are accepted. Max square PNG 512 px, 4 MiB per
PNG, 256 frame references, 32M decoded pixels per pack. Missing slots or
invalid data are rejected. The sample manifests include extra legacy poses,
but the engine uses the required semantic keys.

## Planned 3D pack v2
A separate versioned GLB/skinned-mesh contract with named animations, bone
conventions, bounding box, materials, preview, license metadata, and
optional 2D fallback. This document does not claim 3D support is implemented.
