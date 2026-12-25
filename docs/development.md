# Developing Ubuntu Hotkeys Setup

[Back to the README](../README.md)

## Technology

- Bash installer for GNOME GSettings and systemd user-service setup.
- Rust `lhs-tools` binary for GSettings string-array edits and the window-placement tiler (`src/tiler.rs`).
- Pytest-compatible Python tests that simulate shell behavior without modifying host settings.

## Installer support library

This repository installs and runs **standalone**; sibling repositories only
enhance it and never block installation when absent.

- **Installer support:** the maintained MIT library is included in
  `.installer-support/`, with its license and verifiable source manifest.
  Framework discovery works offline without a private checkout or credentials.

[Linux Monitor & Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys) provides the tiling interface. [Linux Hotkey Window Tools](https://github.com/mikaeltorni/linux_hotkey_window_tools) owns pointer-driven move and resize.

## Tests

Run tests:

```bash
cargo test
python3 -m pytest tests -q
```

Run shell syntax validation:

```bash
bash -n install.sh lib/hotkeys_setup.sh lib/ctrl_back_tiler.sh lib/gsettings_helpers.sh lib/lifecycle.sh
```

## Project structure

- `install.sh` - standalone entrypoint for applying the full hotkey setup.
- `lib/hotkeys_setup.sh` - shared implementation; each hotkey is captured via the shared `isc_capture_hotkey` engine.
- `lib/ctrl_back_tiler.sh` - pointing-device selection and window-placement-tiling user-service installation (configurable modifier + mouse-button trigger).
- `lib/gsettings_helpers.sh` - reusable GSettings list and keybinding helpers sourced by the setup library.
- `lhs-tools` (Rust, `src/`) - GSettings string-array helper (`append`/`remove`), hotkey conflict listing (`conflicts`) and the window-placement tiler (`tiler` / `list-pointers`).
- `lib/lifecycle.sh` - per-component detect/uninstall functions.
- `src/tiler.rs` - window-placement-tiling service (modifier + mouse-button half-tiler) and pointer listing.
- `tests/` - simulation tests.

## Deployment

Before deploying:

```bash
bash -n install.sh lib/hotkeys_setup.sh lib/ctrl_back_tiler.sh lib/gsettings_helpers.sh lib/lifecycle.sh
cargo test
bash tests/test_build_target_dir.sh
python3 -m pytest tests -q
```

Then run:

```bash
bash install.sh
```

Use `sudo bash install.sh` only when you also need the reported root-only
package-management steps.

## Contributing

Keep hotkey values single-sourced. Installer-owned GNOME system bindings belong in named arrays in this repository. Monitor-move and half-tiling bindings belong in `linux_monitor_window_hotkeys`. Avoid hard-coded checkout paths; resolve assets through `SCRIPT_DIR`.

## Mt_stack registration

[MT Stack](https://github.com/mikaeltorni/mt_stack) lists this owner in its
[public installer manifest](https://github.com/mikaeltorni/mt_stack/blob/master/repositories.json).
Select it in the hub or run the component installer from this checkout.
