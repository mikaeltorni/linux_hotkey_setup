# Ubuntu Hotkeys Setup — Configurable GNOME keyboard shortcuts

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

`window_placement_tiling` needs `monitor_window_hotkeys` from [Monitor Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys). MT Stack reuses detected prerequisites and installs and verifies missing ones before applying your selection.

Ubuntu Hotkeys Setup is a configurable GNOME keyboard shortcuts installer for users who want
custom screenshot, numbered workspace, and window placement bindings.
Switch to one of eight workspaces, take the current window along, open the screenshot tool, or tile a window with a mouse button. You can keep the defaults or choose your own keys.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_hotkey_setup)](https://github.com/mikaeltorni/linux_hotkey_setup/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_hotkey_setup)](https://github.com/mikaeltorni/linux_hotkey_setup/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_hotkey_setup)](https://github.com/mikaeltorni/linux_hotkey_setup/issues)

[Quick start](#quick-start) · [Default shortcuts](#default-gnome-keyboard-shortcuts) · [Requirements](#requirements) · [Installation](#installation) · [Configuration](#configuration) · [Troubleshooting](#troubleshooting) · [FAQ](#configurable-gnome-keyboard-shortcuts-faq)

## Quick start

Clone the repository and list its installer components:

```bash
git clone https://github.com/mikaeltorni/linux_hotkey_setup.git
cd linux_hotkey_setup
bash install.sh --list-components
```

From a terminal in your GNOME session, install only the screenshot shortcut and check it:

```bash
bash install.sh --select screenshot
bash install.sh --detect
```

## Default GNOME keyboard shortcuts

| Action | Shortcut | Component |
| --- | --- | --- |
| Open the screenshot tool | `Shift+Super+S` | `screenshot` |
| Take a quick screenshot | `Print` | `screenshot` |
| Switch to workspace 1 | `Super+Z` | `workspace_switch_1` |
| Switch to workspace 2 | `Super+X` | `workspace_switch_2` |
| Switch to workspace 3 | `Super+C` | `workspace_switch_3` |
| Switch to workspace 4 | `Super+A` | `workspace_switch_4` |
| Switch to workspace 5 | `Super+Q` | `workspace_switch_5` |
| Switch to workspace 6 | `Super+W` | `workspace_switch_6` |
| Switch to workspace 7 | `Super+E` | `workspace_switch_7` |
| Switch to workspace 8 | `Super+R` | `workspace_switch_8` |
| Move the window to workspace 1–8 | The workspace shortcut plus `Shift` | `workspace_move_modifier` |
| Open the overview | `Super+Tab` | `workspace_behavior` |
| Tile the window to the right half | `Ctrl` + mouse Back button | `window_placement_tiling` |

To free `Super+Shift+Arrow` for Agent Command Center, run `bash install.sh --select workspace_behavior`. This removes the four shortcuts from GNOME’s monitor and workspace movement actions and keeps their other shortcuts. Changes take effect immediately.

`workspace_behavior` also changes how the desktop works: it sets eight fixed workspaces, turns off GNOME animations, and stops a tap on `Super` alone from opening the overview. It removes the shortcuts for the application grid and quick settings. [Every GNOME setting that changes](docs/configuration.md#gnome-settings-the-installer-changes) is listed in the reference.

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11, in a virtual machine. The screenshot and workspace shortcuts were installed and detected there. Mouse tiling was not tested on it because its virtual mouse has no Back button.
- A running GNOME session, Bash and Python 3.
- Cargo, or Docker/Podman when Cargo is missing, to build the small Rust helper.
  Without either tool, the installer can reuse a current local binary. A failed build or copy stops installation and leaves the previous `dist/lhs-tools` in place.
- For mouse tiling only: a mouse your user can read, access to `/dev/uinput`, and the extension from [Linux Monitor & Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys).
- No accounts or API keys.

## Installation

Open the component menu as your normal desktop user:

```bash
bash install.sh
```

All components are on by default. Press Space to toggle one, Enter to install, or `q` to cancel. To choose components without the menu, list their IDs:

```bash
bash install.sh --select screenshot,workspace_switch_1,workspace_switch_2
```

Shortcuts apply immediately; no GNOME Shell restart is needed. No step needs `sudo` at present.

You can also install this project through [Mt_stack](https://github.com/mikaeltorni/mt_stack). From an Mt_stack checkout, preview the commands first, then run it again without `--dry-run`:

```bash
bash install.sh --workstation --fetch --select linux_hotkey_setup --dry-run
```

Check, update or remove components:

```bash
bash install.sh --detect                        # what is installed
git pull && bash install.sh --reconfigure screenshot
bash install.sh --uninstall screenshot          # remove the shortcut
```

[Installer commands](docs/installer.md) covers `--all`, `--default`, `--config`, `--export-selection` and the menu keys.

See [what the installer changes](docs/installer.md#what-the-installer-changes) and [how to remove everything](docs/installer.md#remove-everything).

## Configuration

### Choose your own shortcuts

Press the keys you want when asked:

```bash
ISC_HOTKEY_INTERACTIVE=1 bash install.sh --reconfigure screenshot
```

In the component menu, press the right arrow on a workspace row to edit its shortcut. Your workspace choices are saved in `~/.config/linux-hotkey-setup/workspace-hotkeys.conf`.

Or set a variable in front of the command:

```bash
HKS_WORKSPACE_SWITCH_2='<Alt><Super>2' bash install.sh --reconfigure workspace_switch_2
```

### Environment variables

| Variable | Default | What it does |
| --- | --- | --- |
| `HKS_SCREENSHOT_HOTKEY` | `<Shift><Super>s` | Shortcut for the screenshot tool |
| `HKS_WORKSPACE_SWITCH_<n>` | see the table above | Shortcut for workspace `<n>`, from 1 to 8 |
| `HKS_WORKSPACE_MOVE_MODIFIER` | `Shift` | Key added to a workspace shortcut to move the window |
| `HKS_WORKSPACE_COUNT` | `8` | Number of fixed workspaces |
| `HKS_WINDOW_PLACEMENT_TILING_TRIGGER` | `Control\|BTN_BACK` | Modifier and mouse button for tiling |
| `ISC_HOTKEY_INTERACTIVE` | `0` | `1` asks you to press each shortcut |

The [configuration reference](docs/configuration.md) lists the remaining variables.

## Troubleshooting

- **Mouse tiling was skipped:** the installer found no readable mouse with a Back button. Restore access to the device, then run `bash install.sh --reconfigure window_placement_tiling`.
- **`Shift+Super+R` starts a screen recording:** run `bash install.sh` again. It removes GNOME's recording shortcut, and no restart is needed.
- **Mouse tiling does nothing:** check that the Linux Monitor & Window Hotkeys extension is installed and active.

The [mouse tiling guide](docs/window-placement-tiling.md) explains the service, its device access and its commands.

## Configurable GNOME keyboard shortcuts FAQ

### How do I choose a new screenshot shortcut?

Run `ISC_HOTKEY_INTERACTIVE=1 bash install.sh --reconfigure screenshot` from your GNOME desktop terminal. The capture screen shows the existing default before you press your chosen keys.

### Can I rebind just one numbered workspace?

Yes. Each workspace has its own component, `workspace_switch_1` through `workspace_switch_8`. Select or reconfigure only the one you want to change.

### How do move-to-workspace shortcuts relate to switch shortcuts?

The installer adds one modifier key to each switch shortcut. With the default `Shift`, `Super+Z` switches to workspace 1 and `Shift+Super+Z` moves the window there.

### Can I use a different pointer button for window tiling?

Yes. Set `HKS_WINDOW_PLACEMENT_TILING_TRIGGER`, for example to `Control|BTN_FORWARD`, and reconfigure `window_placement_tiling`. Your mouse must have that button.

### Where do the monitor and half-screen actions come from?

[Linux Monitor & Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys) provides them. This project adds the mouse button that triggers right-half tiling.

## Related GNOME window and workspace projects

- [Linux Hotkey Window Tools](https://github.com/mikaeltorni/linux_hotkey_window_tools): move and resize windows with the pointer
- [Linux Automatic Window Tiling](https://github.com/mikaeltorni/linux_automatic_window_tiling): tile windows of the same application automatically
- [Linux Workspaces Setup](https://github.com/mikaeltorni/linux_workspaces_setup): the workspace number popup, the Albert launcher shortcut and the middle-click paste blocker

See the [development guide](docs/development.md) for tests, project structure and contributing notes.

## License

[MIT](LICENSE.md). The software is provided "as is", without warranty. It is general-purpose software and is not designed or certified for safety-critical or other high-risk use.
