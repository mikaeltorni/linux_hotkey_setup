# Installer commands and component selection

[Back to the README](../README.md)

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

## What the installer changes

| What | Where |
| --- | --- |
| Screenshot, workspace and navigation shortcuts | Your GNOME settings. See [every setting](configuration.md#gnome-settings-the-installer-changes). |
| Workspace shortcuts you chose | `~/.config/linux-hotkey-setup/workspace-hotkeys.conf` |
| Mouse tiling service (`window_placement_tiling` only) | `~/.config/systemd/user/window-placement-tiling.service` |
| Mouse tiling program (`window_placement_tiling` only) | `~/.local/bin/lhs-tools` |
| Which components are installed | `~/.local/state/isc/receipts/` |

The installer replaces the current values of these GNOME settings. It does not save your old values, so note any custom shortcuts first.

Run the installer as your normal desktop user. It does not install system packages, and no step needs `sudo` at present.

Shortcuts apply at once. You do not need to log out, even though the installer's last message mentions it.

### Allow access to the mouse

Mouse tiling needs your user to read `/dev/input/event*` and write to `/dev/uinput`. This installer does not grant that access. [Linux Keyboard Workflows](https://github.com/mikaeltorni/linux_keyboard_workflows) sets it up as part of its own install. Log out and back in after your access changes, then run:

```bash
bash install.sh --reconfigure window_placement_tiling
```

## Update

```bash
git pull
bash install.sh --detect
bash install.sh --reconfigure screenshot,workspace_behavior
```

List the components you use in the last command. Your saved workspace shortcuts are kept. Set any other custom shortcut again in front of the command, for example `HKS_SCREENSHOT_HOTKEY='<Super>p'`; otherwise it returns to its default.

## Remove everything

```bash
bash install.sh --uninstall screenshot,workspace_behavior,workspace_switch_1,workspace_switch_2,workspace_switch_3,workspace_switch_4,workspace_switch_5,workspace_switch_6,workspace_switch_7,workspace_switch_8,workspace_move_modifier,window_placement_tiling
rm -r ~/.config/linux-hotkey-setup
```

This removes the mouse tiling service and program, and resets most of the changed settings to GNOME's defaults. It cannot bring back custom values you had before.

The uninstaller leaves a few GNOME shortcuts changed: the screenshot tool, screen recording, and the workspace shortcuts the installer had cleared. Reset them with:

```bash
gsettings reset org.gnome.shell.keybindings show-screenshot-ui
gsettings reset org.gnome.shell.keybindings show-screen-recording-ui
for key in switch-to-workspace-{last,left,right,up,down,9,10,11,12} move-to-workspace-{last,9,10,11,12}; do
  gsettings reset org.gnome.desktop.wm.keybindings "$key"
done
```

You can then delete the checkout.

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
