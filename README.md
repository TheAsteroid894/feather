# Feather 🪶

**A lightweight, Chromium-free desktop application runtime written in Rust.**

Feather is an open-source alternative to Electron designed for low memory footprint, fast startup, and native OS integration—starting with **Windows 10 / Windows 11**, with Linux and macOS planned next.

> **Status:** Phase 1 (Foundation) implemented — modular Rust workspace, native Win32 windowing (`feather-window`), engine-agnostic renderer abstraction (`feather-renderer`), core lifecycle (`feather-core`), Electron compatibility scaffolding (`feather-electron`), Node.js bridge scaffolding (`feather-node`), CLI (`feather-cli`), and a runnable `hello-feather` example.

---

## Non-Negotiable Principles

- **No Chromium, no CEF, no WebView2** as the primary renderer.
- **Rust core runtime** with direct native Win32 integration (`windows-sys`).
- **Modular & extensible** workspace crates with clear trait boundaries.
- **Honest compatibility** — unsupported Chromium/Electron APIs emit explicit compatibility warnings instead of silently failing.
- **Open-source first** — MIT licensed core, avoiding proprietary rendering engines as mandatory dependencies.

---

## Workspace Architecture

| Crate | Responsibility |
| :--- | :--- |
| [`crates/feather-core`](crates/feather-core) | Runtime lifecycle, configuration, application state, error types, event bus |
| [`crates/feather-window`](crates/feather-window) | Native Win32 window creation, DPI awareness, message loop, resize/move events |
| [`crates/feather-renderer`](crates/feather-renderer) | Engine-agnostic HTML/CSS/JS renderer traits + Phase 1 software/GDI surface backend |
| [`crates/feather-electron`](crates/feather-electron) | Electron compatibility layer (`app`, `BrowserWindow`, `ipcMain`, `ipcRenderer`, `dialog`, `Menu`, `Tray`, `Notification`) with compatibility warnings |
| [`crates/feather-node`](crates/feather-node) | Node.js & npm compatibility abstraction, filesystem/network traits, security policy |
| [`crates/feather-cli`](crates/feather-cli) | `feather` CLI for creating, running, inspecting, and packaging projects |
| [`examples/hello-feather`](examples/hello-feather) | Native Windows "Hello Feather" application using `feather-core`, `feather-window`, and `feather-renderer` |

See [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) for the technology evaluation (Servo vs. Ultralight vs. Sciter, JS engines, Node.js integration) and trade-offs.

---

## Quick Start (Windows 10/11)

### Prerequisites
- [Rust](https://rustup.rs/) (1.75+ MSVC toolchain: `x86_64-pc-windows-msvc`)
- Visual Studio Build Tools with Windows 10/11 SDK

### Build & Run

```powershell
# Run all workspace unit tests
cargo test --workspace

# Run the native Windows Hello Feather example
cargo run -p hello-feather

# Run the Feather CLI
cargo run -p feather-cli -- --help
```

---

## Development Roadmap

### Phase 1: Foundation (Current)
- [x] Modular Rust Cargo workspace (`feather-core`, `feather-window`, `feather-renderer`, `feather-electron`, `feather-node`, `feather-cli`)
- [x] Native Win32 window creation, DPI-aware scaling, message loop, resize/position/close events
- [x] Engine-agnostic `RendererBackend` and `RenderSurface` traits + Phase 1 native Win32 GDI surface backend
- [x] Electron compatibility API types & explicit unsupported-API warning system
- [x] Working `hello-feather` native Windows application

### Phase 2: Rendering
- [ ] Integrate **Servo** (primary open-source HTML/CSS/JS engine) behind `feather-renderer`
- [ ] Load and render local HTML/CSS files and `feather://` custom protocols
- [ ] Execute standard ES2022+ JavaScript and expose DOM-to-Rust bridge

### Phase 3: Compatibility
- [ ] Full `BrowserWindow` lifecycle & multi-window support
- [ ] `ipcMain` / `ipcRenderer` async message channel + `contextBridge`
- [ ] Preload scripts & strict `contextIsolation` sandboxing
- [ ] `feather-node` runtime integration (Node.js APIs & npm package resolution)
- [ ] Native Win32 `dialog`, `Menu`, `Tray` (`Shell_NotifyIconW`), and Toast `Notification`

### Phase 4: Developer Experience
- [ ] `feather init`, `feather dev`, `feather build`, `feather migrate`
- [ ] Automatic Electron `package.json` / AST project detection
- [ ] Compatibility report generator (supported, partial, unsupported Chromium APIs)

### Phase 5: Optimization
- [ ] Memory footprint benchmarks vs. Electron baseline
- [ ] Cold-start latency profiling & binary size stripping
- [ ] Idle CPU/GPU wake-up elimination

---

## License

Licensed under the [MIT License](LICENSE).
