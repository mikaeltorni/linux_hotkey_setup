//! Input device enumeration, capability probing, and pointer selection.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use evdev::uinput::VirtualDeviceBuilder;
use evdev::{Device, EventType, Key, RelativeAxisType};

use crate::logging;
use super::config::{EV_KEY, VIRTUAL_DEVICE_NAME};

/// Sort event device paths by their numeric `eventN` suffix when available.
pub fn input_device_sort_key(path: &str) -> (u8, String) {
    if let Some(suffix) = path.rsplit_once("event").map(|(_, s)| s) {
        if path.contains("/dev/input/") && suffix.chars().all(|c| c.is_ascii_digit()) {
            return (0, format!("{suffix:0>8}"));
        }
    }
    (1, path.to_string())
}

/// Resolve a configured stable path against currently available event nodes.
pub fn select_pointer_path(
    target_device: &str,
    current_pointer: &str,
    paths: &[String],
    realpath: impl Fn(&str) -> String,
    reported_missing: &mut bool,
) -> String {
    if !target_device.is_empty() {
        let resolved = realpath(target_device);
        if paths.iter().any(|p| p == &resolved) {
            *reported_missing = false;
            return resolved;
        }
        if !*reported_missing {
            logging::service(
                "WARN",
                format!("configured pointer device is unavailable: {target_device} -> {resolved}"),
            );
            *reported_missing = true;
        }
        return String::new();
    }
    if paths.iter().any(|p| p == current_pointer) {
        return current_pointer.to_string();
    }
    String::new()
}

/// One open evdev node watched by the tiler service.
pub struct Watched {
    pub device: Device,
    pub path: String,
    pub is_pointer: bool,
    pub watches_ctrl: bool,
    pub grabbed: bool,
    pub grab_failed: bool,
}

/// Prefer the stable `/dev/input/by-id` alias for a physical event node.
fn stable_device_path(path: &Path) -> PathBuf {
    let Ok(resolved) = fs::canonicalize(path) else {
        return path.to_path_buf();
    };
    let by_id = Path::new("/dev/input/by-id");
    if let Ok(entries) = fs::read_dir(by_id) {
        let mut aliases: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.contains("event-mouse"))
                    && fs::canonicalize(p).ok().as_ref() == Some(&resolved)
            })
            .collect();
        aliases.sort();
        if let Some(first) = aliases.into_iter().next() {
            return first;
        }
    }
    path.to_path_buf()
}

/// Return whether a device is a pointing device with a back button.
pub fn is_back_pointer(device: &Device) -> bool {
    let keys = device.supported_keys();
    let rels = device.supported_relative_axes();
    let Some(keys) = keys else { return false };
    let Some(rels) = rels else { return false };
    let has_rel = rels.contains(RelativeAxisType::REL_X) && rels.contains(RelativeAxisType::REL_Y);
    let has_back = keys.contains(Key::KEY_BACK)
        || keys.contains(Key::BTN_SIDE)
        || keys.contains(Key::BTN_EXTRA);
    has_rel && has_back
}

/// Print `path|name` lines for back-button pointers (installer device picker).
pub fn list_pointers() -> i32 {
    let mut devices: Vec<(PathBuf, Device)> = evdev::enumerate().collect();
    devices.sort_by_key(|(path, _)| input_device_sort_key(&path.to_string_lossy()));
    for (path, device) in devices {
        let name = device.name().unwrap_or("").to_string();
        if name.contains("Keychron") || name.contains(VIRTUAL_DEVICE_NAME) {
            continue;
        }
        if !is_back_pointer(&device) {
            continue;
        }
        let stable = stable_device_path(&path);
        println!("{}|{name}", stable.display());
    }
    0
}

/// Return a stable signature for physical evdev nodes without opening them.
///
/// uinput devices are deliberately excluded: Phrase Automation creates and
/// removes virtual relays during normal operation, and that churn must not
/// trigger expensive capability probes against every physical input device.
pub fn physical_input_topology_entry(name: &str, target: &Path) -> Option<String> {
    (name.starts_with("event") && !is_virtual_input_sysfs_path(target))
        .then(|| format!("{name}:{}", target.display()))
}

/// List the currently present physical input event nodes.
pub fn physical_input_topology() -> Vec<String> {
    let Ok(entries) = fs::read_dir("/sys/class/input") else {
        return Vec::new();
    };
    let mut topology = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with("event") {
                return None;
            }
            let target = fs::canonicalize(entry.path()).ok()?;
            physical_input_topology_entry(&name, &target)
        })
        .collect::<Vec<_>>();
    topology.sort();
    topology
}

/// Return whether a stable physical device should supply modifier state.
pub fn should_watch_ctrl_device(name: &str, is_physical: bool, supports_modifier: bool) -> bool {
    supports_modifier && is_physical && !name.starts_with("section-")
}

/// Return whether a sysfs input path belongs to a virtual (uinput) device.
pub fn is_virtual_input_sysfs_path(path: &Path) -> bool {
    path.starts_with("/sys/devices/virtual/input")
}

/// Resolve an event node through sysfs and require a stable physical device.
pub fn is_physical_input_device(path: &Path) -> bool {
    let Some(event_name) = path.file_name() else {
        return false;
    };
    fs::canonicalize(
        Path::new("/sys/class/input")
            .join(event_name)
            .join("device"),
    )
    .is_ok_and(|resolved| !is_virtual_input_sysfs_path(&resolved))
}

/// Choose the first non-keyboard pointing node with a back button.
pub fn find_pointer_path(enumerated: &[(PathBuf, Device)]) -> String {
    for (path, device) in enumerated {
        let name = device.name().unwrap_or("");
        if name == VIRTUAL_DEVICE_NAME || name.contains("Keychron") {
            continue;
        }
        if is_back_pointer(device) {
            return path.to_string_lossy().into_owned();
        }
    }
    String::new()
}

/// Create the virtual uinput relay that forwards grabbed pointer events.
pub fn open_virtual(forward: &HashSet<(u16, u16)>) -> Option<evdev::uinput::VirtualDevice> {
    let mut keys = evdev::AttributeSet::<Key>::new();
    let mut rels = evdev::AttributeSet::<RelativeAxisType>::new();
    let mut has_key = false;
    let mut has_rel = false;
    for (ty, code) in forward {
        if *ty == EV_KEY {
            keys.insert(Key::new(*code));
            has_key = true;
        } else if *ty == EventType::RELATIVE.0 {
            rels.insert(RelativeAxisType(*code));
            has_rel = true;
        }
    }
    if !has_key && !has_rel {
        return None;
    }
    let mut builder = VirtualDeviceBuilder::new().ok()?.name(VIRTUAL_DEVICE_NAME);
    if has_key {
        builder = builder.with_keys(&keys).ok()?;
    }
    if has_rel {
        builder = builder.with_relative_axes(&rels).ok()?;
    }
    match builder.build() {
        Ok(dev) => {
            logging::service("INFO", "opened virtual forwarding input device");
            Some(dev)
        }
        Err(err) => {
            logging::service(
                "ERROR",
                format!("could not open virtual forwarding input device: {err}"),
            );
            None
        }
    }
}
