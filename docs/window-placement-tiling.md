# Mouse window tiling service

[Back to the README](../README.md)

The `window_placement_tiling` component runs a user service that tiles the focused window when you press a mouse button with a modifier key held.

## Install requirements and input handling

The window-placement-tiling trigger (default Ctrl + mouse Back) is handled by `lhs-tools tiler`; its modifier and mouse button are configurable via the capture UI. Normal pointer movement stays on the physical device's direct Xorg/libinput path: the tiler grabs and relays the selected pointer only while the configured modifier is held (and through the matching button release), preserving each physical packet with one `SYN_REPORT`. A relay failure releases the physical pointer immediately. Modifier state is read only from physical input devices, so short-lived virtual relays from Linux Keyboard Workflows or other tools cannot trigger a release/rescan/re-grab cycle for the selected mouse. That state is polled from each physical keyboard with `EVIOCGKEY` every 20 ms instead of being tracked from the event stream alone, because another daemon can hold an exclusive `EVIOCGRAB` on the keyboard (Linux Keyboard Workflows's section interceptor does) — key *state* reads still succeed through a foreign grab while event reads deliver nothing, so the chord keeps working while those tools run. The service checks physical input topology through sysfs and performs full evdev capability probing only at startup or after an actual physical-device change; it does not reopen every mouse and keyboard on a timer.

When you select `window_placement_tiling`, the installer discovers devices
using the desktop account that will run the service. That account needs access
to the input events and `/dev/uinput`. If no suitable mouse is accessible,
the installer skips the service. After restoring access, reapply the component:

```bash
bash install.sh --reconfigure window_placement_tiling
bash install.sh --detect
```

## Service and `lhs-tools` commands

The `window_placement_tiling` component installs the systemd user unit
`window-placement-tiling.service` (`ExecStart=~/.local/bin/lhs-tools tiler`,
`MemoryHigh=32M`, `MemoryMax=64M`; the legacy `ctrl-back-window-tiler.service`
is migrated automatically). The unit environment carries `HKS_CTRL_BACK_TILE_DEVICE`
(chosen via `lhs-tools list-pointers`), `HKS_WINDOW_PLACEMENT_TILE_MODIFIER`, and
`HKS_WINDOW_PLACEMENT_TILE_BUTTON`; the tiler drives the sibling
`monitor-window-hotkeys@local` extension over D-Bus
(`busctl … TileRightHalf`).

`lhs-tools` subcommands: `tiler` (run the pointer-relay tiler),
`list-pointers` (print candidate pointer devices), `conflicts` (list current accelerators from `gsettings list-recursively` input), `append|remove <value>`
(edit a gsettings string array, `HKS_CURRENT=…` env), installed to
`~/.local/bin/lhs-tools`. On a terminal, `ISC_HOTKEY_INTERACTIVE=1` enables
press-to-capture for the hotkey fields.

## Troubleshooting

- If the window-placement-tiling service cannot find a pointing device with a browser-back button, it skips the service setup.
- The window-placement-tiling service discards each forwarded event after emission and runs with a 64 MiB systemd memory ceiling, preventing a malformed or amplified input stream from exhausting system RAM.
- If `Shift+Super+R` triggers GNOME's screen recording instead of move-to-workspace-8, the installer's unbinding of `org.gnome.shell.keybindings show-screen-recording-ui` has not taken effect yet. Re-run `bash install.sh`. This is a `gsettings` keybinding change, which GNOME Shell applies live, so no Shell reload is needed. Verify with `gsettings get org.gnome.shell.keybindings show-screen-recording-ui` returning `@as []`.
