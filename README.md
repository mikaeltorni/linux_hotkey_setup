# Ubuntu Hotkeys Setup — Configurable GNOME keyboard shortcuts

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

The `window_placement_tiling` component uses the D-Bus tiling interface from the Monitor Window Hotkeys extension. The Mt_stack workstation installer reuses the installed extension or applies its installer first. [Linux Monitor Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys)

Ubuntu Hotkeys Setup is a configurable GNOME keyboard shortcuts installer for users who want
custom screenshot, numbered workspace, and window placement bindings.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_hotkey_setup)](https://github.com/mikaeltorni/linux_hotkey_setup/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_hotkey_setup)](https://github.com/mikaeltorni/linux_hotkey_setup/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_hotkey_setup)](https://github.com/mikaeltorni/linux_hotkey_setup/issues)

[Installation](#installation) · [Configuration](#configuration) · [Component selection](#component-selection) · [Troubleshooting](#troubleshooting) · [MIT license](LICENSE.md)

## Quick start

Run inside the target user's GNOME desktop session. The screenshot component changes the current desktop binding.

Clone the repository and list its installer components:

```bash
git clone https://github.com/mikaeltorni/linux_hotkey_setup.git
cd linux_hotkey_setup
bash install.sh --list-components
```

Apply the selected components in the target GNOME session and check the result:

```bash
bash install.sh --select screenshot
bash install.sh --detect
```

The Ubuntu 24.04.5 GNOME 46 X11 workstation VM installed and detected the selected screenshot and workspace shortcut components. Its virtual mouse lacked the Back button needed by the pointer tiler.

It owns the configurable screenshot shortcut, numbered workspace switching and moving (up to 8 workspaces), and the window placement tiling user service (formerly the "Ctrl+Back window tiler"). Every hotkey can be chosen interactively through the shared press-to-capture engine. Automatic same-application tiling now installs from the sibling `linux_automatic_window_tiling` repository, pointer-driven window move/resize hotkeys from `linux_hotkey_window_tools`, monitor-move + half-tiling + Super+U send-mode from `linux_monitor_window_hotkeys`, and the numbered workspace popup extension from `linux_workspaces_setup` — each a standalone, directly-installed repository that configures its hotkeys the same interactive way. The Albert launcher toggle binding and the xmousepasteblock primary-paste blocker service also live in `linux_workspaces_setup`.

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11 — the workstation VM used for verification.
- A GNOME Shell desktop session with gsettings access; the optional window-placement-tiling service uses the bundled `lhs-tools` helper

## Repository dependencies

This repository installs and runs **standalone**; sibling repositories only
enhance it and never block installation when absent.

- **Installer support:** the maintained MIT library is included in
  `.installer-support/`, with its license and verifiable source manifest.
  Framework discovery works offline without a private checkout or credentials.

[Linux Monitor & Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys) provides the tiling interface. [Linux Hotkey Window Tools](https://github.com/mikaeltorni/linux_hotkey_window_tools) owns pointer-driven move and resize.

## Technology Stack

- Bash installer for GNOME GSettings and systemd user-service setup.
- Rust `lhs-tools` binary for GSettings string-array edits and the window-placement tiler (`src/tiler.rs`).
- Pytest-compatible Python tests that simulate shell behavior without modifying host settings.

## Installation

```bash
bash install.sh
```

This runs in user mode by default. Root-only steps such as `apt` are skipped
and reported; run `sudo bash install.sh` only when you need to apply them.
GSettings and user-service operations run as the target desktop user.

This repository does not ship a GNOME Shell extension, so a Shell reload is
not required after install. Restart `window-placement-tiling.service` after
tiler code changes.

## Development Workflow

Run tests:

```bash
cargo test
python3 -m pytest tests -q
```

Run shell syntax validation:

```bash
bash -n install.sh lib/hotkeys_setup.sh lib/ctrl_back_tiler.sh lib/gsettings_helpers.sh lib/lifecycle.sh
```

## Project Structure

- `install.sh` - standalone entrypoint for applying the full hotkey setup.
- `lib/hotkeys_setup.sh` - shared implementation; each hotkey is captured via the shared `isc_capture_hotkey` engine.
- `lib/ctrl_back_tiler.sh` - pointing-device selection and window-placement-tiling user-service installation (configurable modifier + mouse-button trigger).
- `lib/gsettings_helpers.sh` - reusable GSettings list and keybinding helpers sourced by the setup library.
- `lhs-tools` (Rust, `src/`) - GSettings string-array helper (`append`/`remove`) and the window-placement tiler (`tiler` / `list-pointers`).
- `lib/lifecycle.sh` - per-component detect/uninstall functions.
- `src/tiler.rs` - window-placement-tiling service (modifier + mouse-button half-tiler) and pointer listing.
- `tests/` - simulation tests.

## Configuration

Important defaults:

Interactive capture is used on a terminal; these are the shown defaults and the
environment overrides for automated runs:

- `HKS_WORKSPACE_COUNT=8` (numbered workspaces created; capture walks up to 8)
- `HKS_SCREENSHOT_HOTKEY` overrides the screenshot default `<Shift><Super>s`
- `HKS_WORKSPACE_SWITCH_<n>` overrides one switch field; `HKS_WORKSPACE_MOVE_MODIFIER`
  controls every derived move binding (default `Shift`)
- `HKS_WINDOW_PLACEMENT_TILING_TRIGGER` overrides the tiling trigger (default `Control|BTN_BACK`)

Pointer-driven window move (`<Alt><Super>W` drag) and resize (`<Alt><Super>E`
center scaling) now live in the standalone `linux_hotkey_window_tools`
repository, installed directly by the master installer. Monitor-move,
half-tiling, and Super+U send-mode live in `linux_monitor_window_hotkeys`.

The window-placement-tiling trigger (default Ctrl + mouse Back) is handled by `lhs-tools tiler`; its modifier and mouse button are configurable via the capture UI. Normal pointer movement stays on the physical device's direct Xorg/libinput path: the tiler grabs and relays the selected pointer only while the configured modifier is held (and through the matching button release), preserving each physical packet with one `SYN_REPORT`. A relay failure releases the physical pointer immediately. Modifier state is read only from physical input devices, so short-lived virtual relays from Linux Keyboard Workflows or other tools cannot trigger a release/rescan/re-grab cycle for the selected mouse. That state is polled from each physical keyboard with `EVIOCGKEY` every 20 ms instead of being tracked from the event stream alone, because another daemon can hold an exclusive `EVIOCGRAB` on the keyboard (Linux Keyboard Workflows's section interceptor does) — key *state* reads still succeed through a foreign grab while event reads deliver nothing, so the chord keeps working while those tools run. The service checks physical input topology through sysfs and performs full evdev capability probing only at startup or after an actual physical-device change; it does not reopen every mouse and keyboard on a timer.

When you select `window_placement_tiling`, the installer discovers devices
using the desktop account that will run the service. That account needs access
to the input events and `/dev/uinput`. If no suitable mouse is accessible,
the installer skips the service. After restoring access, reapply the component:

```bash
bash install.sh --reconfigure window_placement_tiling
bash install.sh --detect
```


Automatic same-application tiling (`linux_automatic_window_tiling`) and
pointer-driven move/resize (`linux_hotkey_window_tools`) are standalone,
directly-installed repositories that own their own extensions, schemas, and
configurable hotkeys (chosen through the same shared capture engine).

### Default hotkey map

| Action | Default | Env override |
|---|---|---|
| Screenshot UI | `<Shift><Super>s` | `HKS_SCREENSHOT_HOTKEY` / `HKS_SCREENSHOT_UI_BINDINGS` |
| Quick screenshot | `Print` | `HKS_SCREENSHOT_QUICK_BINDINGS` |
| Overview | `<Super>Tab` | `HKS_OVERVIEW_BINDINGS` |
| Switch to workspace 1–8 | `<Super>Z` `X` `C` `A` `Q` `W` `E` `R` | `HKS_WORKSPACE_SWITCH_<n>` |
| Move window to workspace 1–8 | switch chord + `Shift` | `HKS_WORKSPACE_MOVE_MODIFIER` (default `Shift`) |
| Move window left/right/up/down | `<Super><Shift><Arrow>` | `HKS_SUPER_ARROW_MOVE_BINDINGS` |
| Ctrl+Back mouse tile | `Control` + `BTN_BACK` → right half | `HKS_WINDOW_PLACEMENT_TILING_TRIGGER`, `HKS_WINDOW_PLACEMENT_TILE_MODIFIER`, `HKS_WINDOW_PLACEMENT_TILE_BUTTON` |

### Full gsettings reference

The installer sets or clears these system keys:

- `org.gnome.shell.keybindings`: `show-screenshot-ui`, `screenshot` = the bindings above; `toggle-overview` = `<Super>Tab`; `toggle-application-view` and `toggle-quick-settings` cleared.
- `org.gnome.settings-daemon.plugins.media-keys`: `screenshot`, `screenshot-clip` = `Print`; `show-screen-recording-ui` cleared; the legacy `custom-keybindings/custom-screenshot/` entry is removed.
- `org.gnome.desktop.wm.keybindings`: `switch-to-workspace-1..8` = Super+Z/X/C/A/Q/W/E/R; `move-to-workspace-1..8` = +Shift; `move-to-workspace-left/right/up/down` = Super+Shift+arrows; `switch/move-to-workspace-last|left|right|up|down` and `switch/move-to-workspace-9..12` cleared.
- `org.gnome.mutter`: `dynamic-workspaces false`, `overlay-key ''`, `workspaces-only-on-primary false`.
- `org.gnome.desktop.wm.preferences`: `num-workspaces` = `HKS_WORKSPACE_COUNT` (default 8).
- `org.gnome.desktop.interface`: `enable-animations false`.
- `org.gnome.shell.app-switcher` / `window-switcher`: `current-workspace-only true`.

Persisted typed fields live in `~/.config/linux-hotkey-setup/workspace-hotkeys.conf`
(keys `HKS_WORKSPACE_SWITCH_<n>`, `HKS_WORKSPACE_MOVE_MODIFIER`; override the path with
`HKS_WORKSPACE_HOTKEY_CONFIG`). Legacy `FEATURES=a,b` is forwarded to `--select`.

### window-placement-tiling service and `lhs-tools`

The `window_placement_tiling` component installs the systemd user unit
`window-placement-tiling.service` (`ExecStart=~/.local/bin/lhs-tools tiler`,
`MemoryHigh=32M`, `MemoryMax=64M`; the legacy `ctrl-back-window-tiler.service`
is migrated automatically). The unit environment carries `HKS_CTRL_BACK_TILE_DEVICE`
(chosen via `lhs-tools list-pointers`), `HKS_WINDOW_PLACEMENT_TILE_MODIFIER`, and
`HKS_WINDOW_PLACEMENT_TILE_BUTTON`; the tiler drives the sibling
`monitor-window-hotkeys@local` extension over D-Bus
(`busctl … TileRightHalf`).

`lhs-tools` subcommands: `tiler` (run the pointer-relay tiler),
`list-pointers` (print candidate pointer devices), `append|remove <value>`
(edit a gsettings string array, `HKS_CURRENT=…` env), installed to
`~/.local/bin/lhs-tools`. On a terminal, `ISC_HOTKEY_INTERACTIVE=1` enables
press-to-capture for the hotkey fields.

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
| `HKS_WORKSPACE_SWITCH_BINDINGS` | Full default list of `n:accelerator` switch bindings | `1:<Super>Z … 8:<Super>R` | `install.sh`, `lib/hotkeys_setup.sh` |
| `HKS_SUPER_ARROW_MOVE_BINDINGS` | Move-window left/right/up/down accelerators | `<Super><Shift><Arrow>` | `install.sh`, `lib/hotkeys_setup.sh`, `lib/lifecycle.sh` |
| `HKS_SCREENSHOT_UI_BINDINGS` | Screenshot UI accelerator(s) | `<Shift><Super>s` | `install.sh`, `lib/hotkeys_setup.sh`, `lib/lifecycle.sh` |
| `HKS_SCREENSHOT_QUICK_BINDINGS` | Quick screenshot accelerator(s) | `Print` | `install.sh`, `lib/hotkeys_setup.sh`, `lib/lifecycle.sh` |
| `HKS_SCREENSHOT_HOTKEY` | Non-interactive override for the screenshot UI hotkey | unset | `lib/hotkeys_setup.sh` (shared `isc_capture_hotkey` override) |
| `HKS_OVERVIEW_BINDINGS` | Overview (app grid) accelerator(s) | `<Super>Tab` | `install.sh`, `lib/hotkeys_setup.sh` |
| `HKS_WINDOW_PLACEMENT_TILING_TRIGGER` | Non-interactive override for the tiling trigger (`MOD|BUTTON`) | `Control\|BTN_BACK` | `lib/ctrl_back_tiler.sh` (shared `isc_capture_hotkey` override) |
| `HKS_SELECTED_INPUT_DEVICE` | Pin the pointing device for the tiler instead of prompting | unset (auto-detect) | `lib/ctrl_back_tiler.sh` |
| `HKS_CTRL_BACK_TILE_DEVICE` | Device filter pinned in the tiler unit | selected device path | written: `lib/ctrl_back_tiler.sh` unit `Environment=`; read: `src/tiler/runtime.rs` |
| `HKS_WINDOW_PLACEMENT_TILE_MODIFIER` | Modifier that triggers tiling in the tiler service | `Control` | written: `lib/ctrl_back_tiler.sh` unit `Environment=`; read: `src/tiler/config.rs` |
| `HKS_WINDOW_PLACEMENT_TILE_BUTTON` | Mouse button that triggers tiling in the tiler service | `BTN_BACK` | written: `lib/ctrl_back_tiler.sh` unit `Environment=`; read: `src/tiler/config.rs` |
| `HKS_CURRENT` | Current gsettings string-array value for `lhs-tools append\|remove` | unset (`[]`) | `lib/gsettings_helpers.sh`, read: `src/gsettings_strv.rs` |
| `HKS_LOG_DIR` | Directory for the `lhs-tools` log file | `<repo>/.log` | read: `src/logging.rs` |
| `HKS_BIN` | Prebuilt `lhs-tools` binary path (skips the build) | unset (build on demand) | `lib/lhs_bin.sh`, `lib/ctrl_back_tiler.sh` |
| `HKS_RUST_IMAGE` | Docker image used to build `lhs-tools` | `rust:1.99.1-bookworm` | `scripts/build_lhs_tools.sh` |
| `HKS_WORKSPACE_FIELD_INDEX` | Workspace field currently being edited (internal hand-off) | `0` | `lib/workspace_hotkey_fields.sh` |

## Troubleshooting

- If the window-placement-tiling service cannot find a pointing device with a browser-back button, it skips the service setup.
- The window-placement-tiling service discards each forwarded event after emission and runs with a 64 MiB systemd memory ceiling, preventing a malformed or amplified input stream from exhausting system RAM.
- If `Shift+Super+R` triggers GNOME's screen recording instead of move-to-workspace-8, the installer's unbinding of `org.gnome.shell.keybindings show-screen-recording-ui` has not taken effect yet. Re-run `bash install.sh`. This is a `gsettings` keybinding change, which GNOME Shell applies live, so no Shell reload is needed. Verify with `gsettings get org.gnome.shell.keybindings show-screen-recording-ui` returning `@as []`.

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

## Setup-chain membership

[MT Stack](https://github.com/mikaeltorni/mt_stack) lists this owner in its
[public installer manifest](https://github.com/mikaeltorni/mt_stack/blob/master/repositories.json).
Select it in the hub or run the component installer from this checkout.

## Component selection

Run this repository's `install.sh` directly for an interactive component
menu. MT Stack can pass component selections to the same installer.

```bash
bash install.sh                 # interactive component selection (TTY), else defaults
bash install.sh --default       # install all default-on components, no prompts
bash install.sh --all           # install every component, no prompts
bash install.sh --select a,b    # install exactly these component ids
bash install.sh --list-components  # print: id<TAB>label<TAB>default
```

In the interactive menu, **space** toggles a component, `a`/`n` select all
or none, and **Enter** installs the selection. Components:

A plain install applies each shown default. On a workspace switch or move
modifier row, press RIGHT to open its typed rebind field. Switch fields accept
multiple modifiers plus exactly one key and display values such as `Super+W`;
the move field accepts one modifier (`Shift`, `Ctrl`, `Alt`, or `Super`) and is
rejected if it would duplicate a switch chord. Values persist under
`~/.config/linux-hotkey-setup/workspace-hotkeys.conf` for both standalone and
master installations.

| Component id | Description | Default |
|---|---|---|
| `screenshot` | Screenshot shortcut (default `<Shift><Super>s`) | on |
| `workspace_behavior` | Static workspace count and shared navigation behavior | on |
| `workspace_switch_1` … `workspace_switch_8` | Editable switch field per workspace | on |
| `workspace_move_modifier` | One modifier added to every switch chord for moving windows | on |
| `window_placement_tiling` | Window placement tiling service (Ctrl + mouse Back) | on |

Automatic same-application window tiling, the pointer-driven window move/resize
hotkeys, and the numbered workspace popup extension are now their own
directly-installed repositories (`linux_automatic_window_tiling`,
`linux_hotkey_window_tools`, and `linux_workspaces_setup`), each configuring its
hotkeys through the same shared press-to-capture engine.

The standalone and master installers both discover these rows from
`bash install.sh --list-components`. For example, reconfigure only
`workspace_switch_2` with RIGHT in either menu, or script that row with
`HKS_WORKSPACE_SWITCH_2='<Alt><Super>2'`.


## Detect, reconfigure, and uninstall

This installer tracks what it has installed and can re-apply or remove it, so you
can refresh configuration after a repo update or cleanly back a feature out.

```bash
bash install.sh --detect            # show each component as installed|absent
bash install.sh --reconfigure a,b   # re-apply (idempotent) these component ids
bash install.sh --uninstall a,b     # uninstall these component ids
```

In the interactive menu (run `bash install.sh` on a terminal, or via the master
installer), already-installed components show a green `✓`. Select one with
**space** to **reconfigure** it (`~`), press **`u`** to mark it for **uninstall**
(`✗`), or press **`r`** to reconfigure every installed component at once. Detection
uses a live check where deterministic and otherwise an install receipt under
`${XDG_STATE_HOME:-~/.local/state}/isc/receipts/`; a component without a reversal
step simply clears that receipt on uninstall.

## Disclaimer

This software is provided under the MIT License on an **“as is”** basis, without warranties of any kind. To the maximum extent permitted by applicable law, the authors and copyright holders shall not be liable for any claims, damages, losses, or other liability arising from the use of this software.

You are solely responsible for determining whether this software is suitable, safe, lawful, and appropriate for your intended use. Unless explicitly stated otherwise, this project is general-purpose software and is not designed, tested, certified, or approved for safety-critical, medical, automotive, aviation, industrial-control, life-support, cybersecurity-critical, financial-critical, or other high-risk use cases.

The authors and copyright holders make no guarantees regarding security, reliability, availability, correctness, compliance, non-infringement, or fitness for any particular purpose.

This notice is intended to clarify the nature of the project and does not impose additional restrictions beyond the MIT License.

## Configurable GNOME keyboard shortcuts FAQ

### How do I choose a new screenshot shortcut?

Run `ISC_HOTKEY_INTERACTIVE=1 bash install.sh --reconfigure screenshot` from your GNOME desktop terminal. The capture screen shows the existing default before you press your chosen chord.

### Can I rebind just one numbered workspace?

Yes. Run `bash install.sh --list-components` to see `workspace_switch_1` through `workspace_switch_8`. Select or reconfigure only the component you want to change.

### How do move-to-workspace shortcuts relate to switch shortcuts?

The installer derives move shortcuts by adding the configured move modifier to the switch bindings. Shift is the default modifier.

### Can I use a different pointer button for window tiling?

Configure `HKS_WINDOW_PLACEMENT_TILING_TRIGGER` for the supported button combination. The desktop must expose a supported input device and button.

### Where do the monitor and half-screen actions come from?

Linux Monitor & Window Hotkeys provides the GNOME Shell actions and D-Bus interface. Ubuntu Hotkeys Setup supplies the configurable bindings and pointer tiler service.

## Installer lifecycle

Run these commands from this checkout. The component IDs printed by discovery
are the same IDs used by the terminal menu and programmatic actions.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open component selection on a terminal; use the default/config selection otherwise. |
| `bash install.sh --help` | Show accepted options (`-h` is equivalent). |
| `bash install.sh --list-components` | Print component IDs, labels and defaults. |
| `bash install.sh --default` | Apply default-on components. |
| `bash install.sh --all` | Apply every component. |
| `bash install.sh --select ID,...` | Apply exactly the named components. |
| `bash install.sh --reconfigure ID,...` | Reapply those components through the same install operations. |
| `bash install.sh --uninstall ID,...` | Run the selected removal operations. |
| `bash install.sh --detect` | Print `ID<TAB>installed` or `ID<TAB>absent`. |
| `bash install.sh --export-selection` | Print selection JSON without applying it. |

The shared interface also accepts `--config NAME` (an installation JSON name
or path) and `--auth` (explicit permission for authenticated component actions).
`--config=NAME`, `--select=ID,...`, `--reconfigure=ID,...`,
`--uninstall=ID,...` and `--configure-component=ID` are equivalent forms.
Advanced discovery is available through `--list-configurable-components`,
`--list-select-configure-components` and `--list-component-config-values`;
`--configure-component ID` opens an available nested screen. Atomic owners
return empty advanced listings and reject unavailable nested configuration.

Explicit `--select ""` selects no optional components; a defined mandatory core
or installation preflight still runs. `--uninstall ""` is a no-op. Unknown or
duplicate IDs, missing operands and conflicting modes reject before component
installation/removal. Help, discovery, detection and export perform no installation.
Cancelling the component menu performs no install/removal. Configuration screens
may save their own settings when explicitly accepted.

The shared terminal screen uses arrows to move, Space to toggle, Enter to
apply and `q`/Escape to cancel; installed components support `u` for removal.
A right-arrow detail action appears where the owner provides configuration.
Removal-only selections skip core installation.

The licensed `.installer-support/` package is generated by
`linux_installation_scripts_functions`; `manifest.json` records provenance and
SHA-256 hashes, and `LICENSE.md` retains the MIT grant. It is a shared library
subset, not an application checkout. The default bootstrap requires no private
download or sibling repository. Explicit `ISC_COMPONENT_LIB_DIR` /
`ISC_FUNCTIONS_DIR` overrides remain available for development and the old setup
chain. Regenerate support from its owner rather than editing copies. Bash and
Python 3 are needed for this library; project build/runtime requirements above
still apply.

For example, inspect IDs first, then use the same ID with either interface:

```bash
bash install.sh --list-components
bash install.sh --select screenshot
bash install.sh --detect
bash install.sh --uninstall screenshot
```
