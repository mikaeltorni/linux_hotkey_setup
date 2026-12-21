//! Tiler service loop: topology rescans, event dispatch, grabs, D-Bus tiling.

use std::collections::HashSet;
use std::env;
use std::fs;
use std::os::unix::io::AsRawFd;
use std::path::PathBuf;
use std::time::Instant;

use evdev::{Device, EventType, InputEvent};
use nix::sys::select::{select, FdSet};
use nix::sys::time::{TimeVal, TimeValLike};

use crate::logging;
use super::config::{
    configured_button_codes, configured_modifier_codes, DBUS_BUS_NAME, DBUS_INTERFACE,
    DBUS_OBJECT_PATH, EV_KEY, MAX_FORWARD_PACKET_EVENTS, MODIFIER_POLL_INTERVAL,
    TOPOLOGY_CHECK_INTERVAL, VIRTUAL_DEVICE_NAME,
};
use super::devices::{
    find_pointer_path, input_device_sort_key, is_back_pointer, is_physical_input_device,
    open_virtual, physical_input_topology, select_pointer_path, should_watch_ctrl_device,
    Watched,
};
use super::logic::TilerLogic;

/// Ask the monitor-window-hotkeys extension to tile the focused window right.
fn tile_right() {
    let status = std::process::Command::new("busctl")
        .args([
            "--user",
            "call",
            DBUS_BUS_NAME,
            DBUS_OBJECT_PATH,
            DBUS_INTERFACE,
            "TileRightHalf",
        ])
        .status();
    match status {
        Ok(st) if st.success() => {
            logging::service("INFO", "tiled focused window to the right half")
        }
        Ok(st) => logging::service("ERROR", format!("D-Bus tiling failed: status {st}")),
        Err(err) => logging::service("ERROR", format!("D-Bus tiling failed: {err}")),
    }
}

/// Refresh the physical input topology and request a rescan on change.
///
/// # Arguments
///     topology: Last seen topology signature list.
///     rescan_requested: Flag set when the topology changed.
///     last_check: Instant of the previous topology check.
fn maybe_check_topology(
    topology: &mut Vec<String>,
    rescan_requested: &mut bool,
    last_check: &mut Instant,
) {
    if last_check.elapsed() >= TOPOLOGY_CHECK_INTERVAL {
        let current_topology = physical_input_topology();
        if current_topology != *topology {
            *topology = current_topology;
            *rescan_requested = true;
        }
        *last_check = Instant::now();
    }
}

/// Build the select() fd set over all watched devices.
///
/// # Arguments
///     watched: Currently open input devices.
///
/// # Returns
///     The populated fd set and the highest fd in it.
fn build_fd_set(watched: &[Watched]) -> (FdSet, i32) {
    let mut fds = FdSet::new();
    let mut max_fd = 0;
    for entry in watched {
        let fd = entry.device.as_raw_fd();
        fds.insert(fd);
        if fd > max_fd {
            max_fd = fd;
        }
    }
    (fds, max_fd)
}

/// Block until a watched device is readable or the poll interval elapses.
///
/// # Arguments
///     max_fd: Highest fd in the set.
///     fds: Mutable fd set consumed by select().
///
/// # Returns
///     True when at least one device has events ready.
fn wait_for_events(max_fd: i32, fds: &mut FdSet) -> bool {
    let mut timeout = TimeVal::milliseconds(MODIFIER_POLL_INTERVAL.as_millis() as i64);
    matches!(select(max_fd + 1, Some(fds), None, None, Some(&mut timeout)), Ok(n) if n > 0)
}

/// Collect the fds that select() marked readable.
///
/// # Arguments
///     watched: Currently open input devices.
///     fds: fd set after select() returned ready.
///
/// # Returns
///     The ready fds in watch order.
fn ready_fds(watched: &[Watched], fds: &FdSet) -> Vec<i32> {
    watched
        .iter()
        .map(|e| e.device.as_raw_fd())
        .filter(|fd| fds.contains(*fd))
        .collect()
}

/// Read and dispatch every event from the ready devices.
///
/// # Arguments
///     watched: Currently open input devices (grabs are synced in place).
///     ready: Ready fds from `ready_fds`.
///     logic: Tiler decision state.
///     virtual_dev: Virtual forwarding relay, dropped when emit fails.
///
/// # Returns
///     True when a device read failed and the watch list must be rebuilt.
fn drain_ready_events(
    watched: &mut [Watched],
    ready: &[i32],
    logic: &mut TilerLogic,
    virtual_dev: &mut Option<evdev::uinput::VirtualDevice>,
) -> bool {
    let mut disconnected = false;
    for fd in ready {
        let Some(idx) = watched.iter().position(|e| e.device.as_raw_fd() == *fd) else {
            continue;
        };
        let events = match watched[idx].device.fetch_events() {
            Ok(iter) => iter.collect::<Vec<_>>(),
            Err(err) => {
                logging::service("WARN", format!("device read failed: {err}"));
                disconnected = true;
                break;
            }
        };
        let path = watched[idx].path.clone();
        for event in events {
            let grabbed = watched[idx].grabbed;
            handle_live_event(logic, virtual_dev, &path, grabbed, event);
            sync_pointer_grabs(watched, logic, virtual_dev.is_some() && logic.ui_ok);
        }
    }
    disconnected
}

/// Drop all watch state after a device read failure.
///
/// # Arguments
///     target: Configured `HKS_CTRL_BACK_TILE_DEVICE` value.
///     pointer_path: Selected pointer path, cleared when no device is configured.
///     watched: Watch list to clear.
///     logic: Tiler state whose stale modifier keys are dropped.
///     rescan_requested: Flag set so the main loop rebuilds the watch list.
fn handle_disconnect(
    target: &str,
    pointer_path: &mut String,
    watched: &mut Vec<Watched>,
    logic: &mut TilerLogic,
    rescan_requested: &mut bool,
) {
    watched.clear();
    // Closed nodes can never report a modifier release, so drop their
    // state instead of leaving the pointer grabbed on a phantom chord.
    logic.forget_missing_devices(&HashSet::new());
    *rescan_requested = true;
    if target.is_empty() {
        pointer_path.clear();
    }
}

/// Run the tiler service until the process is stopped.
pub fn run() -> ! {
    logging::service("INFO", "running in direct D-Bus mode");
    let target = env::var("HKS_CTRL_BACK_TILE_DEVICE").unwrap_or_default();
    let mut logic = TilerLogic {
        ctrl_codes: configured_modifier_codes(),
        back_codes: configured_button_codes(),
        ..TilerLogic::default()
    };
    let mut watched: Vec<Watched> = Vec::new();
    let mut virtual_dev = None;
    let mut topology = Vec::new();
    let mut last_topology_check = Instant::now() - TOPOLOGY_CHECK_INTERVAL;
    let mut last_modifier_poll = Instant::now() - MODIFIER_POLL_INTERVAL;
    let mut rescan_requested = true;
    let mut reported_missing = false;
    let mut pointer_path = target.clone();

    loop {
        maybe_check_topology(&mut topology, &mut rescan_requested, &mut last_topology_check);
        if rescan_requested {
            rescan(
                &target,
                &mut pointer_path,
                &mut reported_missing,
                &mut watched,
                &mut logic,
                &mut virtual_dev,
            );
            rescan_requested = false;
        }
        if watched.is_empty() {
            std::thread::sleep(TOPOLOGY_CHECK_INTERVAL);
            continue;
        }
        if last_modifier_poll.elapsed() >= MODIFIER_POLL_INTERVAL {
            poll_modifier_state(&watched, &mut logic);
            sync_pointer_grabs(&mut watched, &logic, virtual_dev.is_some() && logic.ui_ok);
            last_modifier_poll = Instant::now();
        }
        let (mut fds, max_fd) = build_fd_set(&watched);
        if !wait_for_events(max_fd, &mut fds) {
            continue;
        }
        let ready = ready_fds(&watched, &fds);
        let disconnected = drain_ready_events(&mut watched, &ready, &mut logic, &mut virtual_dev);
        if disconnected {
            handle_disconnect(
                &target,
                &mut pointer_path,
                &mut watched,
                &mut logic,
                &mut rescan_requested,
            );
        }
    }
}

/// Refresh modifier state from every watched keyboard via `EVIOCGKEY`.
///
/// # Arguments
///     watched: Currently open input devices.
///     logic: Tiler state whose `ctrl_pressed` set is updated in place.
///
/// State reads keep working while another process holds an exclusive grab on
/// the keyboard, which event reads do not.
pub fn poll_modifier_state(watched: &[Watched], logic: &mut TilerLogic) {
    let codes = logic.ctrl_codes.clone();
    for entry in watched.iter().filter(|entry| entry.watches_ctrl) {
        let Ok(state) = entry.device.get_key_state() else {
            continue;
        };
        let active: HashSet<u16> = state
            .iter()
            .map(|key| key.code())
            .filter(|code| codes.contains(code))
            .collect();
        logic.apply_modifier_state(&entry.path, &active);
    }
}

/// Dispatch one live input event and flush any completed forward packet.
pub fn handle_live_event(
    logic: &mut TilerLogic,
    virtual_dev: &mut Option<evdev::uinput::VirtualDevice>,
    path: &str,
    grabbed: bool,
    event: InputEvent,
) {
    let event_type = event.event_type().0;
    let code = event.code();
    let value = event.value();
    let packet_boundary = event.event_type() == EventType::SYNCHRONIZATION && code == 0;
    let tiles_before = logic.tile_calls;
    if event.event_type() == EventType::KEY {
        logic.handle_key(path, grabbed, code, value);
    } else {
        logic.handle_other(grabbed, event_type, code, value);
    }
    if logic.tile_calls > tiles_before {
        tile_right();
    }
    if let Some(packet) = take_forwarded_packet(logic, packet_boundary) {
        if let Some(ui) = virtual_dev.as_mut() {
            let events: Vec<InputEvent> = packet
                .into_iter()
                .map(|(event_type, code, value)| {
                    InputEvent::new(EventType(event_type), code, value)
                })
                .collect();
            // evdev::VirtualDevice::emit appends exactly one SYN_REPORT. Feed it
            // the physical packet without its boundary so REL_X/REL_Y remain
            // atomic and the virtual device does not generate duplicate SYNs.
            if ui.emit(&events).is_err() {
                logging::service(
                    "ERROR",
                    format!("could not forward input event {event_type}/{code}"),
                );
                *virtual_dev = None;
                logic.ui_ok = false;
            }
        }
    }
}

/// Take a completed physical packet, with a bounded fallback for malformed input.
pub fn take_forwarded_packet(
    logic: &mut TilerLogic,
    packet_boundary: bool,
) -> Option<Vec<(u16, u16, i32)>> {
    if logic.forwarded.is_empty()
        || (!packet_boundary && logic.forwarded.len() < MAX_FORWARD_PACKET_EVENTS)
    {
        return None;
    }
    Some(std::mem::take(&mut logic.forwarded))
}

/// Keep the physical pointer direct except while the configured chord is live.
pub fn pointer_should_be_grabbed(logic: &TilerLogic) -> bool {
    !logic.ctrl_pressed.is_empty() || !logic.suppressed.is_empty()
}

/// Enter or leave exclusive pointer capture as the modifier chord changes.
pub fn sync_pointer_grabs(watched: &mut [Watched], logic: &TilerLogic, relay_available: bool) {
    let should_grab = relay_available && pointer_should_be_grabbed(logic);
    for entry in watched.iter_mut().filter(|entry| entry.is_pointer) {
        if should_grab && !entry.grabbed && !entry.grab_failed {
            match entry.device.grab() {
                Ok(()) => entry.grabbed = true,
                Err(err) => {
                    entry.grab_failed = true;
                    logging::service(
                        "ERROR",
                        format!("could not grab {} for tiling chord: {err}", entry.path),
                    );
                }
            }
        } else if !should_grab && entry.grabbed {
            if let Err(err) = entry.device.ungrab() {
                logging::service(
                    "ERROR",
                    format!("could not release {} after tiling chord: {err}", entry.path),
                );
            }
            entry.grabbed = false;
            entry.grab_failed = false;
        } else if !should_grab {
            // Permit one fresh grab attempt on the next modifier press.
            entry.grab_failed = false;
        }
    }
}

/// Resolve which pointer the rescan should watch.
///
/// # Arguments
///     target: Configured `HKS_CTRL_BACK_TILE_DEVICE` value.
///     pointer_path: Currently selected pointer, updated in place.
///     enumerated: Sorted open device list.
///     paths: Stringified paths of the enumerated devices.
///     reported_missing: Warn-once flag for an unavailable configured device.
fn select_rescan_pointer(
    target: &str,
    pointer_path: &mut String,
    enumerated: &[(PathBuf, Device)],
    paths: &[String],
    reported_missing: &mut bool,
) {
    let mut selected = select_pointer_path(
        target,
        pointer_path,
        paths,
        |p| {
            fs::canonicalize(p)
                .map(|x| x.to_string_lossy().into_owned())
                .unwrap_or_else(|_| p.to_string())
        },
        reported_missing,
    );
    if selected.is_empty() && target.is_empty() {
        selected = find_pointer_path(enumerated);
    }
    if !selected.is_empty() {
        *pointer_path = selected;
    }
}

/// Extend the forward capability set with a pointer's keys and relative axes.
///
/// # Arguments
///     device: The pointer device being watched.
///     forward: Capability set to extend in place.
fn collect_pointer_forward_caps(device: &Device, forward: &mut HashSet<(u16, u16)>) {
    if let Some(keys) = device.supported_keys() {
        for key in keys.iter() {
            forward.insert((EV_KEY, key.code()));
        }
    }
    if let Some(rels) = device.supported_relative_axes() {
        for axis in rels.iter() {
            forward.insert((EventType::RELATIVE.0, axis.0));
        }
    }
}

/// Open watchers for every newly appeared modifier source or the pointer.
///
/// # Arguments
///     enumerated: Sorted open device list.
///     open: Paths already watched, skipped here.
///     pointer_path: Selected pointer path; cleared when it is not a back-button device.
///     logic: Tiler state used for modifier capability checks.
///     watched: Watch list to extend in place.
///     forward: Forward capability set to extend in place.
fn watch_new_devices(
    enumerated: Vec<(PathBuf, Device)>,
    open: &HashSet<String>,
    pointer_path: &mut String,
    logic: &TilerLogic,
    watched: &mut Vec<Watched>,
    forward: &mut HashSet<(u16, u16)>,
) {
    for (path, device) in enumerated {
        let path_s = path.to_string_lossy().into_owned();
        if open.contains(&path_s) {
            continue;
        }
        let name = device.name().unwrap_or("").to_string();
        if name == VIRTUAL_DEVICE_NAME {
            continue;
        }
        let keys = device.supported_keys();
        let supports_modifier = keys.is_some_and(|k| {
            logic
                .ctrl_codes
                .iter()
                .any(|code| k.iter().any(|key| key.code() == *code))
        });
        // Watching uinput relays duplicates physical modifier input and makes
        // their normal teardown churn the grabbed pointer. Resolve through
        // sysfs because uinput can publish a non-empty "physical" label such
        // as py-evdev-uinput even though the kernel device is virtual.
        let watches_ctrl =
            should_watch_ctrl_device(&name, is_physical_input_device(&path), supports_modifier);
        let is_pointer = path_s == *pointer_path;
        if !watches_ctrl && !is_pointer {
            continue;
        }
        if is_pointer {
            if !is_back_pointer(&device) {
                logging::service(
                    "WARN",
                    format!("{path_s} is not a back-button pointing device"),
                );
                pointer_path.clear();
                continue;
            }
            collect_pointer_forward_caps(&device, forward);
        }
        let mode = if is_pointer {
            "direct pointer; chord-only grab"
        } else {
            "modifier monitor"
        };
        logging::service("INFO", format!("watching {path_s}: {name} [{mode}]"));
        watched.push(Watched {
            device,
            path: path_s,
            is_pointer,
            watches_ctrl,
            grabbed: false,
            grab_failed: false,
        });
    }
}

/// Recreate the virtual relay when a pointer is watched and caps changed.
///
/// # Arguments
///     virtual_dev: Current relay, replaced in place when stale.
///     logic: Tiler state whose forward codes and ui_ok flag are updated.
///     watched: Watch list checked for a pointer entry.
///     caps_changed: Whether the forward capability set changed this rescan.
fn refresh_virtual_relay(
    virtual_dev: &mut Option<evdev::uinput::VirtualDevice>,
    logic: &mut TilerLogic,
    watched: &[Watched],
    caps_changed: bool,
) {
    if watched.iter().any(|w| w.is_pointer) && (virtual_dev.is_none() || caps_changed) {
        *virtual_dev = open_virtual(&logic.forward_codes);
        logic.ui_ok = virtual_dev.is_some();
    }
}

/// Re-enumerate input devices and rebuild the watch list.
pub fn rescan(
    target: &str,
    pointer_path: &mut String,
    reported_missing: &mut bool,
    watched: &mut Vec<Watched>,
    logic: &mut TilerLogic,
    virtual_dev: &mut Option<evdev::uinput::VirtualDevice>,
) {
    let mut enumerated: Vec<(PathBuf, Device)> = evdev::enumerate().collect();
    enumerated.sort_by_key(|(path, _)| input_device_sort_key(&path.to_string_lossy()));
    let paths: Vec<String> = enumerated
        .iter()
        .map(|(p, _)| p.to_string_lossy().into_owned())
        .collect();
    select_rescan_pointer(target, pointer_path, &enumerated, &paths, reported_missing);

    let open: HashSet<String> = watched.iter().map(|w| w.path.clone()).collect();
    let mut forward: HashSet<(u16, u16)> = logic.forward_codes.clone();
    watch_new_devices(enumerated, &open, pointer_path, logic, watched, &mut forward);
    let caps_changed = logic.forward_codes != forward;
    logic.forward_codes = forward;
    refresh_virtual_relay(virtual_dev, logic, watched, caps_changed);
    sync_pointer_grabs(watched, logic, virtual_dev.is_some() && logic.ui_ok);
}

/// CLI: `tiler` or `list-pointers`.
pub fn run_cli(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        None | Some("tiler") => run(),
        Some("list-pointers") => super::devices::list_pointers(),
        Some(other) => {
            eprintln!("Usage: lhs-tools tiler|list-pointers (got {other})");
            2
        }
    }
}
