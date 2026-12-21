//! Key/button evdev codes and environment-driven tiler configuration.

use std::collections::HashSet;
use std::env;
use std::time::Duration;

pub const EV_KEY: u16 = 1;
pub const KEY_LEFTCTRL: u16 = 29;
pub const KEY_RIGHTCTRL: u16 = 97;
pub const KEY_LEFTALT: u16 = 56;
pub const KEY_RIGHTALT: u16 = 100;
pub const KEY_LEFTMETA: u16 = 125;
pub const KEY_RIGHTMETA: u16 = 126;
pub const KEY_LEFTSHIFT: u16 = 42;
pub const KEY_RIGHTSHIFT: u16 = 54;
pub const KEY_BACK: u16 = 158;
pub const BTN_SIDE: u16 = 275;
pub const BTN_EXTRA: u16 = 276;
pub const BTN_FORWARD: u16 = 277;

pub const VIRTUAL_DEVICE_NAME: &str = "ctrl-back-window-tiler";
pub const DBUS_BUS_NAME: &str = "org.gnome.shell.extensions.MonitorWindowHotkeys";
pub const DBUS_OBJECT_PATH: &str = "/org/gnome/shell/extensions/monitor_window_hotkeys";
pub const DBUS_INTERFACE: &str = "org.gnome.shell.extensions.MonitorWindowHotkeys";
pub const TOPOLOGY_CHECK_INTERVAL: Duration = Duration::from_secs(2);
pub const MAX_FORWARD_PACKET_EVENTS: usize = 256;
/// How often the tiler re-reads modifier key state from watched keyboards.
///
/// Event streaming alone is not enough: another daemon (Phrase Automation's
/// section interceptor) holds an exclusive `EVIOCGRAB` on the keyboards, so
/// no modifier events ever reach this service. `EVIOCGKEY` state reads keep
/// working through a foreign grab, so the chord is detected from state.
pub const MODIFIER_POLL_INTERVAL: Duration = Duration::from_millis(20);

/// Map a modifier name to its left/right evdev key codes.
///
/// # Arguments
///     name: Modifier name from `HKS_WINDOW_PLACEMENT_TILE_MODIFIER`.
///
/// # Returns
///     The set of evdev key codes for that modifier (empty when unknown).
pub fn modifier_codes_for(name: &str) -> HashSet<u16> {
    match name {
        "Control" => HashSet::from([KEY_LEFTCTRL, KEY_RIGHTCTRL]),
        "Alt" => HashSet::from([KEY_LEFTALT, KEY_RIGHTALT]),
        "Super" => HashSet::from([KEY_LEFTMETA, KEY_RIGHTMETA]),
        "Shift" => HashSet::from([KEY_LEFTSHIFT, KEY_RIGHTSHIFT]),
        _ => HashSet::new(),
    }
}

/// Map a button name to its evdev button codes.
///
/// # Arguments
///     name: Button name from `HKS_WINDOW_PLACEMENT_TILE_BUTTON`.
///
/// # Returns
///     The set of evdev button codes for that button.
pub fn button_codes_for(name: &str) -> HashSet<u16> {
    match name {
        "BTN_FORWARD" => HashSet::from([BTN_FORWARD, BTN_EXTRA]),
        _ => HashSet::from([KEY_BACK, BTN_SIDE, BTN_EXTRA]),
    }
}

/// Return evdev codes for `HKS_WINDOW_PLACEMENT_TILE_MODIFIER` (default Control).
pub fn configured_modifier_codes() -> HashSet<u16> {
    let names = env::var("HKS_WINDOW_PLACEMENT_TILE_MODIFIER").unwrap_or_else(|_| "Control".into());
    let mut codes = HashSet::new();
    for name in names.replace('|', "+").split('+') {
        codes.extend(modifier_codes_for(name.trim()));
    }
    if codes.is_empty() {
        modifier_codes_for("Control")
    } else {
        codes
    }
}

/// Return evdev codes for `HKS_WINDOW_PLACEMENT_TILE_BUTTON` (default BTN_BACK).
pub fn configured_button_codes() -> HashSet<u16> {
    let name = env::var("HKS_WINDOW_PLACEMENT_TILE_BUTTON").unwrap_or_else(|_| "BTN_BACK".into());
    button_codes_for(name.trim())
}
