# Architecture / Roadmap

- Open-source scope: pet runtime, input event abstractions, local rule state,
  character and animation pack format, default examples, rendering modes.
- Selected target: Rust portable core, Tauri 2 desktop window/tray, Three.js
  low-poly GLB with a uniform bone and animation contract, fixed camera.
  Retain Canvas2D sprite mode for power-saving and compatibility.
- Platform-specific mouse event handling and click-through window adapters:
  Windows, macOS, Linux X11. Wayland global cursor restrictions must be
  respected; no covert input capture or permission bypass.
- No backend service or network requirement for local pet. Social,
  payments, commerce and creator settlement are outside this repository.
- Real acceptance requires separate platform builds, visible local overlay
  and input verification, asset pack tests, and idle performance. Compile
  success is not runtime or user acceptance.

Current Windows reference host uses WinForms/GDI+; it is a proven 2D behavior
baseline while the Rust/Tauri 2 host is developed. Avoid maintaining separate
product logic per OS. Keep the reference host until native feature parity.
