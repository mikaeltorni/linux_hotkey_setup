//! Ctrl + mouse-Back window-placement tiler.
//!
//! Grabs the selected pointer, forwards every other event through a virtual
//! uinput device, and calls the monitor-window-hotkeys D-Bus `TileRightHalf`
//! method when the configured modifier + button chord is pressed.
//!
//! Thin facade: the implementation lives in the sibling modules below and the
//! original public names are re-exported here so every caller works unchanged.

mod config;
mod devices;
mod logic;
mod runtime;

// Re-export the original public names; in this binary crate only `run_cli` is
// reached from `main`, so silence unused-import warnings for the rest.
#[allow(unused_imports)]
pub use config::{configured_button_codes, configured_modifier_codes};
#[allow(unused_imports)]
pub use devices::{input_device_sort_key, list_pointers, select_pointer_path};
#[allow(unused_imports)]
pub use logic::TilerLogic;
#[allow(unused_imports)]
pub use runtime::{run, run_cli};

#[cfg(test)]
mod tests {
    use super::config::{BTN_SIDE, EV_KEY, KEY_LEFTCTRL, MAX_FORWARD_PACKET_EVENTS};
    use super::devices::{
        is_virtual_input_sysfs_path, physical_input_topology_entry, should_watch_ctrl_device,
        Watched,
    };
    use super::runtime::{
        handle_live_event, poll_modifier_state, pointer_should_be_grabbed, take_forwarded_packet,
    };
    use super::*;
    use evdev::uinput::VirtualDeviceBuilder;
    use evdev::{Device, EventType, InputEvent, Key, RelativeAxisType};
    use std::collections::HashSet;
    use std::path::Path;
    use std::time::Duration;

    #[test]
    fn input_devices_are_sorted_by_numeric_event_suffix() {
        let mut paths = vec![
            "/dev/input/event13".to_string(),
            "/dev/input/event4".to_string(),
            "/dev/input/event6".to_string(),
        ];
        paths.sort_by_key(|p| input_device_sort_key(p));
        assert_eq!(
            paths,
            vec![
                "/dev/input/event4".to_string(),
                "/dev/input/event6".to_string(),
                "/dev/input/event13".to_string()
            ]
        );
    }

    #[test]
    fn configured_stable_pointer_path_is_resolved() {
        let mut reported = false;
        let selected = select_pointer_path(
            "/dev/input/by-id/razer-event-mouse",
            "",
            &["/dev/input/event4".into(), "/dev/input/event13".into()],
            |_| "/dev/input/event4".into(),
            &mut reported,
        );
        assert_eq!(selected, "/dev/input/event4");
    }

    #[test]
    fn missing_configured_pointer_does_not_fall_back() {
        let mut reported = false;
        let selected = select_pointer_path(
            "/dev/input/by-id/razer-event-mouse",
            "/dev/input/event4",
            &["/dev/input/event13".into()],
            |_| "/dev/input/event99".into(),
            &mut reported,
        );
        assert_eq!(selected, "");
        assert!(reported);
    }

    /// End-to-end proof that modifier polling survives a foreign exclusive
    /// grab: create a uinput keyboard, grab it from a second handle the way
    /// Phrase Automation's interceptor does, and confirm the tiler still sees
    /// the modifier go down and up. Requires write access to /dev/uinput.
    #[test]
    fn polled_state_survives_a_foreign_exclusive_grab() {
        let mut keys = evdev::AttributeSet::<Key>::new();
        keys.insert(Key::KEY_LEFTCTRL);
        let Ok(builder) = VirtualDeviceBuilder::new() else {
            eprintln!("skipping: /dev/uinput unavailable");
            return;
        };
        let Ok(mut fake) = builder
            .name("lhs-tools-grab-probe")
            .with_keys(&keys)
            .and_then(|b| b.build())
        else {
            eprintln!("skipping: could not build uinput device");
            return;
        };
        std::thread::sleep(Duration::from_millis(300));
        let Some(path) = evdev::enumerate()
            .find_map(|(path, dev)| (dev.name() == Some("lhs-tools-grab-probe")).then_some(path))
        else {
            eprintln!("skipping: probe device did not appear");
            return;
        };
        let (Ok(mut foreign), Ok(reader)) = (Device::open(&path), Device::open(&path)) else {
            eprintln!("skipping: could not open probe device");
            return;
        };
        if foreign.grab().is_err() {
            eprintln!("skipping: could not take the foreign grab");
            return;
        }

        let mut logic = TilerLogic::default();
        let watched = vec![Watched {
            device: reader,
            path: path.to_string_lossy().into_owned(),
            is_pointer: false,
            watches_ctrl: true,
            grabbed: false,
            grab_failed: false,
        }];

        fake.emit(&[InputEvent::new(EventType::KEY, KEY_LEFTCTRL, 1)])
            .expect("emit press");
        std::thread::sleep(Duration::from_millis(150));
        poll_modifier_state(&watched, &mut logic);
        assert!(
            pointer_should_be_grabbed(&logic),
            "modifier state must be visible through a foreign exclusive grab"
        );

        fake.emit(&[InputEvent::new(EventType::KEY, KEY_LEFTCTRL, 0)])
            .expect("emit release");
        std::thread::sleep(Duration::from_millis(150));
        poll_modifier_state(&watched, &mut logic);
        assert!(!pointer_should_be_grabbed(&logic));
        let _ = foreign.ungrab();
    }

    #[test]
    fn polled_modifier_state_arms_and_disarms_the_chord() {
        let mut tiler = TilerLogic::default();
        tiler.apply_modifier_state("/dev/input/event30", &HashSet::from([KEY_LEFTCTRL]));
        assert!(pointer_should_be_grabbed(&tiler));
        tiler.handle_key("/dev/input/mouse", true, BTN_SIDE, 1);
        tiler.handle_key("/dev/input/mouse", true, BTN_SIDE, 0);
        assert_eq!(tiler.tile_calls, 1);
        assert!(tiler.forwarded.is_empty());

        tiler.apply_modifier_state("/dev/input/event30", &HashSet::new());
        assert!(!pointer_should_be_grabbed(&tiler));
    }

    #[test]
    fn polled_state_does_not_duplicate_event_driven_modifier_tracking() {
        let mut tiler = TilerLogic::default();
        tiler.handle_key("/dev/input/event30", false, KEY_LEFTCTRL, 1);
        tiler.apply_modifier_state("/dev/input/event30", &HashSet::from([KEY_LEFTCTRL]));
        assert_eq!(tiler.ctrl_pressed.len(), 1);
        tiler.apply_modifier_state("/dev/input/event30", &HashSet::new());
        assert!(tiler.ctrl_pressed.is_empty());
    }

    #[test]
    fn vanished_devices_do_not_leave_the_pointer_grabbed() {
        let mut tiler = TilerLogic::default();
        tiler.apply_modifier_state("/dev/input/event30", &HashSet::from([KEY_LEFTCTRL]));
        tiler.handle_key("/dev/input/mouse", true, BTN_SIDE, 1);
        assert!(pointer_should_be_grabbed(&tiler));
        tiler.forget_missing_devices(&HashSet::new());
        assert!(!pointer_should_be_grabbed(&tiler));
    }

    #[test]
    fn ctrl_back_is_consumed_and_tiles_once() {
        let mut tiler = TilerLogic::default();
        tiler.handle_key("/dev/input/keyboard", false, KEY_LEFTCTRL, 1);
        tiler.handle_key("/dev/input/mouse", true, BTN_SIDE, 1);
        tiler.handle_key("/dev/input/mouse", true, BTN_SIDE, 0);
        assert_eq!(tiler.tile_calls, 1);
        assert!(tiler.forwarded.is_empty());
        assert!(tiler.suppressed.is_empty());
    }

    #[test]
    fn plain_back_is_forwarded_to_applications() {
        let mut tiler = TilerLogic::default();
        tiler.handle_key("/dev/input/mouse", true, BTN_SIDE, 1);
        tiler.handle_key("/dev/input/mouse", true, BTN_SIDE, 0);
        assert_eq!(
            tiler.forwarded,
            vec![(EV_KEY, BTN_SIDE, 1), (EV_KEY, BTN_SIDE, 0)]
        );
    }

    #[test]
    fn ungrabbed_ctrl_back_is_not_tiled_or_relayed() {
        let mut tiler = TilerLogic::default();
        tiler.handle_key("/dev/input/keyboard", false, KEY_LEFTCTRL, 1);
        tiler.handle_key("/dev/input/mouse", false, BTN_SIDE, 1);
        tiler.handle_key("/dev/input/mouse", false, BTN_SIDE, 0);
        assert_eq!(tiler.tile_calls, 0);
        assert!(tiler.forwarded.is_empty());
        assert!(tiler.suppressed.is_empty());
    }

    #[test]
    fn pointer_grab_lasts_through_suppressed_button_release() {
        let mut tiler = TilerLogic::default();
        assert!(!pointer_should_be_grabbed(&tiler));
        tiler.handle_key("/dev/input/keyboard", false, KEY_LEFTCTRL, 1);
        assert!(pointer_should_be_grabbed(&tiler));
        tiler.handle_key("/dev/input/mouse", true, BTN_SIDE, 1);
        tiler.handle_key("/dev/input/keyboard", false, KEY_LEFTCTRL, 0);
        assert!(pointer_should_be_grabbed(&tiler));
        tiler.handle_key("/dev/input/mouse", true, BTN_SIDE, 0);
        assert!(!pointer_should_be_grabbed(&tiler));
    }

    #[test]
    fn live_forwarding_does_not_retain_processed_pointer_events() {
        let mut tiler = TilerLogic::default();
        tiler
            .forward_codes
            .insert((EventType::RELATIVE.0, RelativeAxisType::REL_X.0));
        let mut virtual_dev = None;

        for _ in 0..10_000 {
            handle_live_event(
                &mut tiler,
                &mut virtual_dev,
                "/dev/input/mouse",
                true,
                InputEvent::new(EventType::RELATIVE, RelativeAxisType::REL_X.0, 1),
            );
        }

        assert!(tiler.forwarded.len() < MAX_FORWARD_PACKET_EVENTS);
    }

    #[test]
    fn physical_motion_is_flushed_once_at_syn_report() {
        let mut tiler = TilerLogic::default();
        tiler
            .forward_codes
            .insert((EventType::RELATIVE.0, RelativeAxisType::REL_X.0));
        tiler
            .forward_codes
            .insert((EventType::RELATIVE.0, RelativeAxisType::REL_Y.0));

        tiler.handle_other(true, EventType::RELATIVE.0, RelativeAxisType::REL_X.0, 4);
        assert!(take_forwarded_packet(&mut tiler, false).is_none());
        tiler.handle_other(true, EventType::RELATIVE.0, RelativeAxisType::REL_Y.0, -2);
        assert!(take_forwarded_packet(&mut tiler, false).is_none());

        let packet = take_forwarded_packet(&mut tiler, true).expect("physical packet");
        assert_eq!(
            packet,
            vec![
                (EventType::RELATIVE.0, RelativeAxisType::REL_X.0, 4),
                (EventType::RELATIVE.0, RelativeAxisType::REL_Y.0, -2),
            ]
        );
        assert!(tiler.forwarded.is_empty());
    }

    #[test]
    fn transient_virtual_relay_is_not_watched_as_a_modifier_source() {
        assert!(!should_watch_ctrl_device(
            "section-wheel-interceptor",
            false,
            true,
        ));
        assert!(!should_watch_ctrl_device(
            "section-interceptor",
            false,
            true,
        ));
        assert!(should_watch_ctrl_device(
            "Razer Razer Naga V2 HyperSpeed Keyboard",
            true,
            true,
        ));
        assert!(is_virtual_input_sysfs_path(Path::new(
            "/sys/devices/virtual/input/input72"
        )));
        assert!(!is_virtual_input_sysfs_path(Path::new(
            "/sys/devices/pci0000:00/usb1/1-2/input/input7"
        )));
        assert_eq!(
            physical_input_topology_entry(
                "event6",
                Path::new("/sys/devices/pci0000:00/usb1/1-2/input/input7/event6")
            ),
            Some("event6:/sys/devices/pci0000:00/usb1/1-2/input/input7/event6".to_string())
        );
        assert_eq!(
            physical_input_topology_entry(
                "event28",
                Path::new("/sys/devices/virtual/input/input72/event28")
            ),
            None
        );
        assert_eq!(
            physical_input_topology_entry(
                "mouse0",
                Path::new("/sys/devices/pci0000:00/usb1/1-2/input/input7/mouse0")
            ),
            None
        );
    }
}
