# Tauri + React + Typescript

This template should help get you started developing with Tauri, React and Typescript in Vite.

## Recommended IDE Setup

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

## Hyprland integration

Install the generic Lua bootstrap without replacing an existing configuration:

```sh
./scripts/install-display-manager.sh
```

After the `hl` DSL has been initialized in `~/.config/hypr/hyprland.lua`, load the generated file with:

```lua
dofile((os.getenv("XDG_CONFIG_HOME") or (os.getenv("HOME") .. "/.config")) .. "/hypr/scripts/display-manager.lua")
```

The application writes this file when Apply succeeds and applies the same monitor rules through `hyprctl --batch`. It never edits `hyprland.lua`; add the `dofile` line manually and remove or adjust existing `hl.monitor` rules for those outputs to avoid duplicate rules. Hyprland has no separate primary-monitor setting in its monitor rule API, so the primary ID is retained as Display Manager metadata; the active focused monitor cannot be forced by this configuration.

Run `npm run tauri dev` from this directory to start the desktop app. Run `cargo test` from `src-tauri` for isolated tests; tests do not change live monitor state.
