# Limit Theory Redux Launcher

A launcher for Limit Theory Redux on Windows, Linux and macOS, built with Tauri 2, Rust, Nuxt 4, and Vue 3. The interface uses a small set of repository-native Vue components instead of a general-purpose UI framework.

> Limit Theory Redux is in early development. Expect incomplete features and breaking changes.

> **Upgrading from launcher 5.0.1?** Install 0.6.1 manually once from the
> [latest release](https://github.com/Limit-Theory-Redux/ltheory-launcher/releases/latest).
> Automatic updates resume after that reinstall.

## Downloads

Each [release](https://github.com/Limit-Theory-Redux/ltheory-launcher/releases/latest) carries:

- **Windows:** the NSIS installer (`.exe`).
- **Linux:** an AppImage (runs on most distributions; `chmod +x` it first), plus `.deb` and `.rpm` packages.
- **macOS (Apple Silicon):** a `.dmg`. The app is not notarized: on first start, open it from
  *System Settings → Privacy & Security → Open Anyway*.

The launcher installs the game's build for the platform it runs on and keeps it updated.

## Security

- [Security policy](./SECURITY.md)

## Screenshots

### Wide layout

<p align="center">
  <img src="./docs/screenshots/launcher-wide.png" alt="Limit Theory Redux launcher in its wide layout" width="1100" />
</p>

### Compact layout

<p align="center">
  <img src="./docs/screenshots/launcher-compact.png" alt="Limit Theory Redux launcher in its compact layout" width="480" />
</p>

### Game startup

<p align="center">
  <img src="./docs/screenshots/startup-splash.png" alt="Limit Theory Redux game startup progress window" width="640" />
</p>

## Development

## Prerequisites

- [Rust](https://www.rust-lang.org/)
- [Tauri](https://tauri.app/)
- [bun](https://bun.com/)
- On Linux, the WebKitGTK build dependencies:
  `sudo apt-get install libgtk-3-dev libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf`
  (or your distribution's equivalents)

## Developing the app

```sh
bun install
bunx tauri dev
```

## Building the app

```sh
bunx tauri build
```

## Verification

```sh
bun run typecheck
bun run generate
bun audit
cd src-tauri
cargo check
cargo audit --no-fetch
```

## License

Licensed under the [Apache License 2.0](LICENSE). The copyright notice is in [NOTICE](NOTICE).
