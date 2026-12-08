# dashboard

The production desktop app is Electron + Svelte, built with Vite. Electron
starts the Python API; the Svelte renderer talks to it over local HTTP.

An experimental Tauri v2 shell is being developed alongside Electron. It
loads the same Vite/Svelte UI and currently demonstrates folder analysis by
calling the existing Rust scanner directly.

- `npm run dev` starts the Electron app.
- `npm run tauri:dev` starts the Tauri prototype.
- `npm run tauri:build` creates a native bundle for the current host platform.

Tauri builds require the platform prerequisites in the
[Tauri v2 documentation](https://v2.tauri.app/start/prerequisites/). macOS and
Linux bundles must be built and smoke-tested on their respective platforms;
the Windows prototype build does not verify those targets.
