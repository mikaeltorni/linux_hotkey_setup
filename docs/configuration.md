# GNOME keyboard shortcut configuration reference

[Back to the README](../README.md)

Every environment variable and GNOME setting used by Ubuntu Hotkeys Setup. The [README](../README.md#default-gnome-keyboard-shortcuts) lists the default shortcuts.

## Environment variables

All environment variables owned by this repository use the `HKS_` prefix.
Installer knobs are read from the environment by `install.sh` / `lib/*.sh`;
service variables are written into the `window-placement-tiling.service` user
unit (`Environment=` lines in `lib/ctrl_back_tiler.sh`) and read back by
`lhs-tools` (`src/`). When the installer writes a variable into the user's
system it first checks the current environment, the shell rc files, and the
existing unit, and prints a notice if the variable already exists.

| Variable | Meaning | Default | Read / written where |
|---|---|---|---|
| `HKS_WORKSPACE_COUNT` | Number of static GNOME workspaces created | `8` | `install.sh`, `lib/hotkeys_setup.sh`, `lib/lifecycle.sh` |
| `HKS_WORKSPACE_UI_COUNT` | How many switch/move rows the installer offers | `8` | `lib/hotkeys_setup.sh`, `lib/workspace_hotkey_fields.sh`, `lib/lifecycle.sh` |
| `HKS_WORKSPACE_HOTKEY_CONFIG` | Path of the persisted typed-hotkey conf file | `~/.config/linux-hotkey-setup/workspace-hotkeys.conf` | `lib/workspace_hotkey_fields.sh` |
| `HKS_WORKSPACE_SWITCH_<n>` | Override for workspace switch field `<n>` (also the conf-file key and env name read via the shared capture engine) | `<Super>Z/X/C/A/Q/W/E/R` for n=1..8 | `lib/workspace_hotkey_fields.sh`, `lib/hotkeys_setup.sh` |
| `HKS_WORKSPACE_MOVE_MODIFIER` | Modifier added to every switch chord to derive the move-to-workspace bindings | `Shift` | `lib/workspace_hotkey_fields.sh` |
| `HKS_SCREENSHOT_HOTKEY` | Non-interactive override for the screenshot UI hotkey | unset | `lib/hotkeys_setup.sh` (shared `isc_capture_hotkey` override) |
| `HKS_WINDOW_PLACEMENT_TILING_TRIGGER` | Non-interactive override for the tiling trigger (`MOD|BUTTON`) | `Control\|BTN_BACK` | `lib/ctrl_back_tiler.sh` (shared `isc_capture_hotkey` override) |
| `HKS_SELECTED_INPUT_DEVICE` | Pin the pointing device for the tiler instead of prompting | unset (auto-detect) | `lib/ctrl_back_tiler.sh` |
| `HKS_CTRL_BACK_TILE_DEVICE` | Device filter pinned in the tiler unit | selected device path | written: `lib/ctrl_back_tiler.sh` unit `Environment=`; read: `src/tiler/runtime.rs` |
| `HKS_WINDOW_PLACEMENT_TILE_MODIFIER` | Modifier that triggers tiling in the tiler service | `Control` | written: `lib/ctrl_back_tiler.sh` unit `Environment=`; read: `src/tiler/config.rs` |
| `HKS_WINDOW_PLACEMENT_TILE_BUTTON` | Mouse button that triggers tiling in the tiler service | `BTN_BACK` | written: `lib/ctrl_back_tiler.sh` unit `Environment=`; read: `src/tiler/config.rs` |
| `HKS_CURRENT` | Current gsettings string-array value for `lhs-tools append\|remove` | unset (`[]`) | `lib/gsettings_helpers.sh`, read: `src/gsettings_strv.rs` |
| `HKS_LOG_DIR` | Directory for the `lhs-tools` log file | `<repo>/.log` | read: `src/logging.rs` |
| `HKS_BIN` | Prebuilt `lhs-tools` binary path (skips the build) | unset (build on demand) | `lib/lhs_bin.sh`, `lib/ctrl_back_tiler.sh` |
| `HKS_RUST_IMAGE` | Docker image used to build `lhs-tools` | `rust:1.99.1-bookworm` | `scripts/build_lhs_tools.sh` |

`install.sh` sets these shell arrays itself, so exporting them has no effect:
`HKS_SCREENSHOT_UI_BINDINGS`, `HKS_SCREENSHOT_QUICK_BINDINGS`,
`HKS_OVERVIEW_BINDINGS` and `HKS_WORKSPACE_SWITCH_BINDINGS`. They can be set only by a script that sources
`lib/hotkeys_setup.sh` directly. Use `HKS_SCREENSHOT_HOTKEY` and
`HKS_WORKSPACE_SWITCH_<n>` with the installer.

## GNOME settings the installer changes

The installer sets or clears these system keys:

- `org.gnome.shell.keybindings`: `show-screenshot-ui`, `screenshot` = the bindings above; `toggle-overview` = `<Super>Tab`; `toggle-application-view` and `toggle-quick-settings` cleared.
- `org.gnome.settings-daemon.plugins.media-keys`: `screenshot`, `screenshot-clip` = `Print`; `show-screen-recording-ui` cleared; the legacy `custom-keybindings/custom-screenshot/` entry is removed.
- `org.gnome.desktop.wm.keybindings`: `switch-to-workspace-1..8` = Super+Z/X/C/A/Q/W/E/R; `move-to-workspace-1..8` = +Shift; `switch-to-workspace-left/right/up/down`, `switch/move-to-workspace-last` and `switch/move-to-workspace-9..12` cleared.
- `workspace_behavior` removes only `Super+Shift+Arrow` shortcuts from `move-to-monitor-left/right/up/down` and `move-to-workspace-left/right/up/down`. Detection flags any remaining conflicts. Uninstall leaves these eight bindings as they are to preserve custom shortcuts.
- `org.gnome.mutter`: `dynamic-workspaces false`, `overlay-key ''`, `workspaces-only-on-primary false`.
- `org.gnome.desktop.wm.preferences`: `num-workspaces` = `HKS_WORKSPACE_COUNT` (default 8).
- `org.gnome.desktop.interface`: `enable-animations false`.
- `org.gnome.shell.app-switcher` / `window-switcher`: `current-workspace-only true`.

Persisted typed fields live in `~/.config/linux-hotkey-setup/workspace-hotkeys.conf`
(keys `HKS_WORKSPACE_SWITCH_<n>`, `HKS_WORKSPACE_MOVE_MODIFIER`; override the path with
`HKS_WORKSPACE_HOTKEY_CONFIG`). Legacy `FEATURES=a,b` is forwarded to `--select`.
