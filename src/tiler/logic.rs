//! Pure tiler decision logic: modifier tracking and tile-vs-forward decisions.

use std::collections::HashSet;

use super::config::{BTN_EXTRA, BTN_SIDE, EV_KEY, KEY_BACK, KEY_LEFTCTRL, KEY_RIGHTCTRL};

/// In-memory tiler: tracks modifier state and decides tile vs forward.
pub struct TilerLogic {
    pub ctrl_pressed: HashSet<(String, u16)>,
    pub suppressed: HashSet<(String, u16)>,
    pub forwarded: Vec<(u16, u16, i32)>,
    pub tile_calls: usize,
    pub ui_ok: bool,
    pub ctrl_codes: HashSet<u16>,
    pub back_codes: HashSet<u16>,
    pub forward_codes: HashSet<(u16, u16)>,
}

impl Default for TilerLogic {
    fn default() -> Self {
        Self {
            ctrl_pressed: HashSet::new(),
            suppressed: HashSet::new(),
            forwarded: Vec::new(),
            tile_calls: 0,
            ui_ok: true,
            ctrl_codes: HashSet::from([KEY_LEFTCTRL, KEY_RIGHTCTRL]),
            back_codes: HashSet::from([KEY_BACK, BTN_SIDE, BTN_EXTRA]),
            forward_codes: HashSet::from([(EV_KEY, BTN_SIDE), (EV_KEY, KEY_LEFTCTRL)]),
        }
    }
}

impl TilerLogic {
    /// Replace the modifier state tracked for `path` with a polled snapshot.
    ///
    /// # Arguments
    ///     path: Event node the state was read from, used to namespace keys.
    ///     active: Modifier codes currently held down on that device.
    ///
    /// Keeping poll and event updates in the same `(path, code)` namespace
    /// makes the two sources idempotent for devices that deliver both.
    pub fn apply_modifier_state(&mut self, path: &str, active: &HashSet<u16>) {
        for code in self.ctrl_codes.clone() {
            let key = (path.to_string(), code);
            if active.contains(&code) {
                self.ctrl_pressed.insert(key);
            } else {
                self.ctrl_pressed.remove(&key);
            }
        }
    }

    /// Drop modifier and suppression state for devices that went away.
    ///
    /// # Arguments
    ///     live_paths: Event nodes still watched after a rescan.
    ///
    /// Without this, a removed keyboard could leave a modifier stuck down and
    /// hold the pointer in an exclusive grab forever.
    pub fn forget_missing_devices(&mut self, live_paths: &HashSet<String>) {
        self.ctrl_pressed
            .retain(|(path, _)| live_paths.contains(path));
        self.suppressed
            .retain(|(path, _)| live_paths.contains(path));
    }

    /// Handle one EV_KEY event from `path`.
    pub fn handle_key(&mut self, path: &str, grabbed: bool, code: u16, value: i32) {
        if self.ctrl_codes.contains(&code) {
            let key = (path.to_string(), code);
            if value == 0 {
                self.ctrl_pressed.remove(&key);
            } else {
                self.ctrl_pressed.insert(key);
            }
            if grabbed {
                self.forward(EV_KEY, code, value);
            }
            return;
        }
        if self.back_codes.contains(&code) {
            let key = (path.to_string(), code);
            if value == 1 && grabbed && !self.ctrl_pressed.is_empty() {
                self.suppressed.insert(key);
                self.tile_calls += 1;
                return;
            }
            if self.suppressed.contains(&key) {
                if value == 0 {
                    self.suppressed.remove(&key);
                }
                return;
            }
            if grabbed {
                self.forward(EV_KEY, code, value);
            }
            return;
        }
        if grabbed {
            self.forward(EV_KEY, code, value);
        }
    }

    /// Forward a non-key event from a grabbed pointer.
    pub fn handle_other(&mut self, grabbed: bool, event_type: u16, code: u16, value: i32) {
        if grabbed {
            self.forward(event_type, code, value);
        }
    }

    fn forward(&mut self, event_type: u16, code: u16, value: i32) {
        if !self.ui_ok {
            return;
        }
        if !self.forward_codes.contains(&(event_type, code)) {
            return;
        }
        self.forwarded.push((event_type, code, value));
    }
}
