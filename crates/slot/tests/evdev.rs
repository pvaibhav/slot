use std::fs;
use std::path::Path;

use slot::input::evdev::{decode, has_bit, Ev, Keymap, EVENT_BYTES};
use slot_input::{Btn, RawEvent};

fn to_raw(ev: Ev) -> Option<RawEvent> {
    Keymap::BaseOs.to_raw(ev)
}

fn pick_devices(dev: &Path, sys: &Path) -> Vec<std::path::PathBuf> {
    Keymap::BaseOs.pick_devices(dev, sys)
}

fn packet(kind: u16, code: u16, value: i32) -> [u8; EVENT_BYTES] {
    let mut b = [0x11u8; EVENT_BYTES];
    b[16] = kind as u8;
    b[17] = (kind >> 8) as u8;
    b[18] = code as u8;
    b[19] = (code >> 8) as u8;
    b[20..24].copy_from_slice(&value.to_le_bytes());
    b
}

const EV_KEY: u16 = 0x01;
const EV_SW: u16 = 0x05;
const EV_SYN: u16 = 0x00;
const CODE_R1: u16 = 0x135;
const KEY_VOLUMEUP: u16 = 115;
const SW_LID: u16 = 0x00;

#[test]
fn a_key_press_decodes_from_the_evdev_byte_layout() {
    let down = decode(&packet(EV_KEY, CODE_R1, 1)).and_then(to_raw);
    assert_eq!(down, Some(RawEvent::Down(Btn::R1)));
    let up = decode(&packet(EV_KEY, CODE_R1, 0)).and_then(to_raw);
    assert_eq!(up, Some(RawEvent::Up(Btn::R1)));
    let vol = decode(&packet(EV_KEY, KEY_VOLUMEUP, 1)).and_then(to_raw);
    assert_eq!(vol, Some(RawEvent::Down(Btn::VolUp)));
}

#[test]
fn autorepeat_is_not_a_press() {
    assert_eq!(decode(&packet(EV_KEY, CODE_R1, 2)).and_then(to_raw), None);
}

#[test]
fn the_lid_arrives_as_a_switch_rather_than_a_key() {
    let shut = decode(&packet(EV_SW, SW_LID, 1)).and_then(to_raw);
    assert_eq!(shut, Some(RawEvent::Down(Btn::Lid)));
    let open = decode(&packet(EV_SW, SW_LID, 0)).and_then(to_raw);
    assert_eq!(open, Some(RawEvent::Up(Btn::Lid)));
    assert_ne!(
        decode(&packet(EV_KEY, SW_LID, 1)).and_then(to_raw),
        Some(RawEvent::Down(Btn::Lid))
    );
}

#[test]
fn frame_markers_and_unmapped_codes_are_dropped() {
    assert_eq!(decode(&packet(EV_SYN, 0, 0)).and_then(to_raw), None);
    assert_eq!(decode(&packet(EV_KEY, 0x2ff, 1)).and_then(to_raw), None);
}

#[test]
fn a_short_read_decodes_to_nothing_rather_than_panicking() {
    assert!(decode(&[0u8; EVENT_BYTES - 1]).is_none());
    assert!(decode(&[]).is_none());
}

#[test]
fn a_capability_bitmask_is_indexed_from_the_last_word() {
    assert!(has_bit("10 0", 68));
    assert!(!has_bit("10 0", 4));
    assert!(has_bit("8", 3));
    assert!(!has_bit("", 0));
    assert!(!has_bit("0 0 0", 300));
}

fn write(path: &Path, body: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, body).unwrap();
}

fn input_tree() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let (dev, sys) = (d.path().join("dev/input"), d.path().join("sys/class/input"));
    for node in ["event0", "event1", "event2", "mice"] {
        write(&dev.join(node), "");
    }
    write(&sys.join("event0/device/name"), "axp2202-pek\n");
    write(&sys.join("event0/device/capabilities/key"), "0\n");
    write(&sys.join("event1/device/name"), "gpio-keys\n");
    write(
        &sys.join("event1/device/capabilities/key"),
        "1000000000000 0 0 0 0\n",
    );
    write(&sys.join("event2/device/name"), "gpio-keys-lid\n");
    write(&sys.join("event2/device/capabilities/key"), "0\n");
    write(&sys.join("event2/device/capabilities/sw"), "1\n");
    d
}

#[test]
fn devices_are_picked_by_capability_and_never_by_position() {
    let d = input_tree();
    let picked = pick_devices(
        &d.path().join("dev/input"),
        &d.path().join("sys/class/input"),
    );
    let names: Vec<_> = picked
        .iter()
        .filter_map(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["event1", "event2"]);
}

#[test]
fn an_input_node_with_no_sysfs_entry_is_skipped_rather_than_opened() {
    let d = tempfile::tempdir().unwrap();
    write(&d.path().join("dev/input/event0"), "");
    let picked = pick_devices(
        &d.path().join("dev/input"),
        &d.path().join("sys/class/input"),
    );
    assert!(picked.is_empty(), "{picked:?}");
}

#[test]
fn the_survey_reports_the_nodes_that_were_not_opened_too() {
    let d = input_tree();
    let lines = slot::input::trace::survey(
        Keymap::BaseOs,
        &d.path().join("dev/input"),
        &d.path().join("sys/class/input"),
    );
    let line = |node: &str| {
        lines
            .iter()
            .find(|l| l.contains(node))
            .unwrap_or_else(|| panic!("{node} was left out of the survey: {lines:?}"))
            .clone()
    };
    assert!(line("event0").contains("skipped"), "{}", line("event0"));
    assert!(
        line("event0").contains("axp2202-pek"),
        "the survey did not name the node: {}",
        line("event0")
    );
    assert!(line("event1").contains("opened"), "{}", line("event1"));
    assert!(line("event2").contains("opened"), "{}", line("event2"));
}

#[test]
fn an_unmapped_code_is_traced_by_number_rather_than_dropped() {
    let ev = |code| slot::input::evdev::Ev {
        kind: EV_KEY,
        code,
        value: 1,
    };
    let mapped = slot::input::trace::event_line(Keymap::BaseOs, "event1", 12, ev(CODE_R1));
    assert!(mapped.contains("R1"), "{mapped}");
    let unmapped = slot::input::trace::event_line(Keymap::BaseOs, "event1", 13, ev(0x2ff));
    assert!(unmapped.contains("0x2ff"), "{unmapped}");
    assert!(
        unmapped.contains("unmapped"),
        "an unknown code has to say so, or it looks like nothing arrived: {unmapped}"
    );
}

#[test]
fn a_trace_writes_the_survey_to_the_card() {
    let d = input_tree();
    let card = tempfile::tempdir().unwrap();
    let input = slot::input::DeviceInput::open_in(
        Keymap::BaseOs,
        &d.path().join("dev/input"),
        &d.path().join("sys/class/input"),
        card.path(),
        true,
    );
    drop(input);
    let log = std::fs::read_to_string(card.path().join("Logs/input-trace.log"))
        .expect("no trace file reached the card");
    assert!(log.contains("event0 skipped"), "{log}");
    assert!(log.contains("event1 opened"), "{log}");
    assert!(log.contains("gpio-keys-lid"), "{log}");
}

#[test]
fn no_trace_file_is_written_unless_one_was_asked_for() {
    let d = input_tree();
    let card = tempfile::tempdir().unwrap();
    let input = slot::input::DeviceInput::open_in(
        Keymap::BaseOs,
        &d.path().join("dev/input"),
        &d.path().join("sys/class/input"),
        card.path(),
        false,
    );
    drop(input);
    assert!(!card.path().join("Logs/input-trace.log").exists());
}

#[test]
fn the_pad_is_polled_as_fast_as_the_kernel_tick_allows() {
    let d = input_tree();
    let sys = d.path().join("sys/class/input");
    write(&sys.join("event1/device/poll"), "20\n");
    write(&sys.join("event0/device/poll"), "20\n");
    let card = tempfile::tempdir().unwrap();
    let input = slot::input::DeviceInput::open_in(
        Keymap::BaseOs,
        &d.path().join("dev/input"),
        &sys,
        card.path(),
        false,
    );
    drop(input);
    let poll = |node: &str| std::fs::read_to_string(sys.join(node).join("device/poll")).unwrap();
    assert_eq!(
        poll("event1").trim(),
        "10",
        "the pad is still polled at 20 ms"
    );
    assert_eq!(
        poll("event0").trim(),
        "20",
        "a node slot does not read was changed"
    );
}

#[test]
fn a_pad_already_polled_faster_is_left_alone() {
    let d = input_tree();
    let sys = d.path().join("sys/class/input");
    write(&sys.join("event1/device/poll"), "5\n");
    let card = tempfile::tempdir().unwrap();
    drop(slot::input::DeviceInput::open_in(
        Keymap::BaseOs,
        &d.path().join("dev/input"),
        &sys,
        card.path(),
        false,
    ));
    let poll = std::fs::read_to_string(sys.join("event1/device/poll")).unwrap();
    assert_eq!(poll.trim(), "5");
}

#[test]
fn the_pad_maps_by_the_codes_the_device_sends() {
    let expected = [
        (0x130, Btn::A),
        (0x131, Btn::B),
        (0x132, Btn::Y),
        (0x133, Btn::X),
        (0x134, Btn::L1),
        (0x135, Btn::R1),
        (0x136, Btn::Select),
        (0x137, Btn::Start),
        (0x138, Btn::Menu),
        (0x13a, Btn::L2),
        (0x13b, Btn::R2),
        (115, Btn::VolUp),
        (114, Btn::VolDown),
        (116, Btn::Power),
    ];
    for (code, want) in expected {
        assert_eq!(Keymap::BaseOs.btn(code), Some(want), "code {code:#x}");
    }
}

#[test]
fn the_menu_buttons_second_code_is_swallowed() {
    assert_eq!(Keymap::BaseOs.btn(0x162), None);
}

#[test]
fn the_d_pad_arrives_as_a_hat_rather_than_as_keys() {
    let mut hat = slot::input::evdev::Hat::default();
    let ev = |code, value| slot::input::evdev::Ev {
        kind: slot::input::evdev::EV_ABS,
        code,
        value,
    };
    assert_eq!(hat.feed(ev(0x11, -1)), vec![RawEvent::Down(Btn::Up)]);
    assert_eq!(hat.feed(ev(0x11, 0)), vec![RawEvent::Up(Btn::Up)]);
    assert_eq!(hat.feed(ev(0x11, 1)), vec![RawEvent::Down(Btn::Down)]);
    assert_eq!(hat.feed(ev(0x11, 0)), vec![RawEvent::Up(Btn::Down)]);
    assert_eq!(hat.feed(ev(0x10, -1)), vec![RawEvent::Down(Btn::Left)]);
    assert_eq!(hat.feed(ev(0x10, 0)), vec![RawEvent::Up(Btn::Left)]);
    assert_eq!(hat.feed(ev(0x10, 1)), vec![RawEvent::Down(Btn::Right)]);
    assert_eq!(hat.feed(ev(0x10, 0)), vec![RawEvent::Up(Btn::Right)]);
}

#[test]
fn a_hat_swung_end_to_end_releases_before_it_presses() {
    let mut hat = slot::input::evdev::Hat::default();
    let ev = |code, value| slot::input::evdev::Ev {
        kind: slot::input::evdev::EV_ABS,
        code,
        value,
    };
    assert_eq!(hat.feed(ev(0x10, -1)), vec![RawEvent::Down(Btn::Left)]);
    assert_eq!(
        hat.feed(ev(0x10, 1)),
        vec![RawEvent::Up(Btn::Left), RawEvent::Down(Btn::Right)]
    );
    assert!(hat.feed(ev(0x10, 1)).is_empty());
}

#[test]
fn the_node_carrying_only_the_power_key_is_opened() {
    let d = tempfile::tempdir().unwrap();
    let (dev, sys) = (d.path().join("dev/input"), d.path().join("sys/class/input"));
    write(&dev.join("event0"), "");
    write(&sys.join("event0/device/name"), "axp2202-pek\n");
    write(
        &sys.join("event0/device/capabilities/key"),
        "10000000000000 0\n",
    );
    assert_eq!(
        pick_devices(&dev, &sys).len(),
        1,
        "the power node was skipped"
    );
}

#[test]
fn a_hat_axis_is_traced_as_the_axis_it_is() {
    let line = slot::input::trace::event_line(
        Keymap::BaseOs,
        "event1",
        9,
        slot::input::evdev::Ev {
            kind: slot::input::evdev::EV_ABS,
            code: 0x11,
            value: -1,
        },
    );
    assert!(line.contains("hat0y"), "{line}");
    assert!(!line.contains("ignored"), "{line}");
}

fn abs(code: u16, value: i32) -> slot::input::evdev::Ev {
    slot::input::evdev::Ev {
        kind: slot::input::evdev::EV_ABS,
        code,
        value,
    }
}

#[test]
fn the_left_stick_presses_the_d_pad_past_half_tilt() {
    let mut hat = slot::input::evdev::Hat::default();
    hat.steer_with_stick(true);
    assert!(hat.feed(abs(0x03, -1500)).is_empty());
    assert_eq!(hat.feed(abs(0x03, -3000)), vec![RawEvent::Down(Btn::Up)]);
    assert!(hat.feed(abs(0x03, -4000)).is_empty());
    assert_eq!(hat.feed(abs(0x03, 100)), vec![RawEvent::Up(Btn::Up)]);
    assert_eq!(hat.feed(abs(0x02, 4096)), vec![RawEvent::Down(Btn::Right)]);
    assert_eq!(
        hat.feed(abs(0x02, -4096)),
        vec![RawEvent::Up(Btn::Right), RawEvent::Down(Btn::Left)]
    );
}

#[test]
fn with_the_stick_off_it_presses_nothing() {
    let mut hat = slot::input::evdev::Hat::default();
    assert!(hat.feed(abs(0x03, -4096)).is_empty());
    assert!(hat.feed(abs(0x02, 4096)).is_empty());
}

#[test]
fn turning_the_stick_off_mid_tilt_lets_go_on_its_next_move() {
    let mut hat = slot::input::evdev::Hat::default();
    hat.steer_with_stick(true);
    assert_eq!(hat.feed(abs(0x02, 4096)), vec![RawEvent::Down(Btn::Right)]);
    hat.steer_with_stick(false);
    assert_eq!(hat.feed(abs(0x02, 4000)), vec![RawEvent::Up(Btn::Right)]);
}

#[test]
fn the_d_pad_held_through_a_stick_flick_stays_held() {
    let mut hat = slot::input::evdev::Hat::default();
    hat.steer_with_stick(true);
    assert_eq!(hat.feed(abs(0x11, -1)), vec![RawEvent::Down(Btn::Up)]);
    assert!(hat.feed(abs(0x03, -4096)).is_empty());
    assert!(hat.feed(abs(0x03, 0)).is_empty());
    assert_eq!(hat.feed(abs(0x11, 0)), vec![RawEvent::Up(Btn::Up)]);
}

#[test]
fn only_the_skus_nextui_lists_with_a_left_stick_have_one() {
    use slot::input::evdev::has_left_stick;
    for t in [
        "rg34xxsp",
        "rg35xxh",
        "rg35xxpro",
        "rg40xxh",
        "rg40xxv",
        "rgcubexx",
    ] {
        assert!(has_left_stick(t), "{t}");
    }
    for t in ["rgsp", "rg35xxsp", "rg35xxplus", "rg34xx", "rg28xx", ""] {
        assert!(!has_left_stick(t), "{t}");
    }
}

#[test]
fn l3_and_r3_map_on_baseos_and_are_wanted() {
    assert_eq!(Keymap::BaseOs.btn(0x139), Some(Btn::L3));
    assert_eq!(Keymap::BaseOs.btn(0x13c), Some(Btn::R3));
    assert_eq!(
        decode(&packet(EV_KEY, 0x139, 1)).and_then(to_raw),
        Some(RawEvent::Down(Btn::L3))
    );
    assert_eq!(
        decode(&packet(EV_KEY, 0x13c, 0)).and_then(to_raw),
        Some(RawEvent::Up(Btn::R3))
    );
    let d = tempfile::tempdir().unwrap();
    let (dev, sys) = (d.path().join("dev/input"), d.path().join("sys/class/input"));
    write(&dev.join("event0"), "");
    write(&sys.join("event0/device/name"), "thumb-keys\n");
    let mut words = [0u64; 8];
    for code in [0x139usize, 0x13c] {
        words[code / 64] |= 1u64 << (code % 64);
    }
    let mask = words
        .iter()
        .rev()
        .map(|w| format!("{w:x}"))
        .collect::<Vec<_>>()
        .join(" ");
    write(
        &sys.join("event0/device/capabilities/key"),
        &format!("{mask}\n"),
    );
    assert_eq!(pick_devices(&dev, &sys).len(), 1);
}

fn syn() -> slot::input::evdev::Ev {
    slot::input::evdev::Ev {
        kind: slot::input::evdev::EV_SYN,
        code: slot::input::evdev::SYN_REPORT,
        value: 0,
    }
}

#[test]
fn the_right_stick_presses_its_dominant_cardinal_direction_on_syn_report() {
    let mut hat = slot::input::evdev::Hat::default();
    hat.enable_right_stick(true);
    assert!(hat.feed(abs(0x05, -1500)).is_empty());
    assert!(hat.feed(syn()).is_empty());
    assert!(hat.feed(abs(0x05, -3000)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Down(Btn::RStickUp)]);
    // Diagonal wobble still dominated by Y must not fire a second direction.
    assert!(hat.feed(abs(0x04, 2200)).is_empty());
    assert!(hat.feed(syn()).is_empty());
    // Rolling further into X switches cleanly from Up to Right.
    assert!(hat.feed(abs(0x04, 3800)).is_empty());
    assert_eq!(
        hat.feed(syn()),
        vec![
            RawEvent::Up(Btn::RStickUp),
            RawEvent::Down(Btn::RStickRight)
        ]
    );
    // Swinging end-to-end on X releases Right before pressing Left.
    assert!(hat.feed(abs(0x05, 0)).is_empty());
    assert!(hat.feed(abs(0x04, -4096)).is_empty());
    assert_eq!(
        hat.feed(syn()),
        vec![
            RawEvent::Up(Btn::RStickRight),
            RawEvent::Down(Btn::RStickLeft)
        ]
    );
    assert!(hat.feed(abs(0x04, 100)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Up(Btn::RStickLeft)]);
    // Extreme signed minimum must not overflow.
    assert!(hat.feed(abs(0x05, i32::MIN)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Down(Btn::RStickUp)]);
    assert!(hat.feed(abs(0x05, 0)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Up(Btn::RStickUp)]);
}

#[test]
fn diagonal_right_stick_entry_and_release_emit_no_spurious_direction_in_either_axis_order() {
    // X before Y on entry, Y before X on release.
    let mut hat = slot::input::evdev::Hat::default();
    hat.enable_right_stick(true);
    assert!(hat.feed(abs(0x04, 2300)).is_empty());
    assert!(hat.feed(abs(0x05, -3800)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Down(Btn::RStickUp)]);
    assert!(hat.feed(abs(0x05, 0)).is_empty());
    assert!(hat.feed(abs(0x04, 0)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Up(Btn::RStickUp)]);

    // Y before X on entry, X before Y on release.
    assert!(hat.feed(abs(0x05, -3800)).is_empty());
    assert!(hat.feed(abs(0x04, 2300)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Down(Btn::RStickUp)]);
    assert!(hat.feed(abs(0x04, 0)).is_empty());
    assert!(hat.feed(abs(0x05, 0)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Up(Btn::RStickUp)]);
}

#[test]
fn right_stick_hysteresis_holds_through_jitter_and_blocks_sub_deadzone_switch() {
    let mut hat = slot::input::evdev::Hat::default();
    hat.enable_right_stick(true);
    assert!(hat.feed(abs(0x05, -2500)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Down(Btn::RStickUp)]);
    // Dropping to -1800 (between release=1536 and engage=2048) stays held.
    assert!(hat.feed(abs(0x05, -1800)).is_empty());
    assert!(hat.feed(syn()).is_empty());
    // Dropping below release threshold lets go.
    assert!(hat.feed(abs(0x05, -1500)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Up(Btn::RStickUp)]);
    // Re-engaging at -1800 does nothing because it is below engage=2048.
    assert!(hat.feed(abs(0x05, -1800)).is_empty());
    assert!(hat.feed(syn()).is_empty());
    // Tilting X to 1800 while Y returns to 0 cannot engage Right below engage=2048.
    assert!(hat.feed(abs(0x05, -2500)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Down(Btn::RStickUp)]);
    assert!(hat.feed(abs(0x05, 0)).is_empty());
    assert!(hat.feed(abs(0x04, 1800)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Up(Btn::RStickUp)]);
}

#[test]
fn left_stick_dpad_and_right_stick_operate_independently() {
    let mut hat = slot::input::evdev::Hat::default();
    hat.steer_with_stick(true);
    hat.enable_right_stick(true);
    assert_eq!(hat.feed(abs(0x11, -1)), vec![RawEvent::Down(Btn::Up)]);
    assert!(hat.feed(abs(0x04, 3000)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Down(Btn::RStickRight)]);
    assert_eq!(hat.feed(abs(0x02, -3000)), vec![RawEvent::Down(Btn::Left)]);
    assert!(hat.feed(abs(0x04, 0)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Up(Btn::RStickRight)]);
    assert_eq!(hat.feed(abs(0x11, 0)), vec![RawEvent::Up(Btn::Up)]);
    assert_eq!(hat.feed(abs(0x02, 0)), vec![RawEvent::Up(Btn::Left)]);
}

#[test]
fn with_the_right_stick_off_it_presses_nothing_and_releases_when_disabled() {
    let mut hat = slot::input::evdev::Hat::default();
    assert!(hat.feed(abs(0x04, 4096)).is_empty());
    assert!(hat.feed(abs(0x05, -4096)).is_empty());
    assert!(hat.feed(syn()).is_empty());

    hat.enable_right_stick(true);
    assert!(hat.feed(abs(0x04, 4096)).is_empty());
    assert_eq!(hat.feed(syn()), vec![RawEvent::Down(Btn::RStickRight)]);
    hat.enable_right_stick(false);
    assert_eq!(
        hat.feed(abs(0x04, 4000)),
        vec![RawEvent::Up(Btn::RStickRight)]
    );
    assert!(hat.feed(syn()).is_empty());
    assert!(hat.feed(abs(0x04, 4096)).is_empty());
    assert!(hat.feed(syn()).is_empty());
}

#[test]
fn device_input_reads_l3_r3_and_right_stick_packets_when_enabled() {
    use slot_input::InputSource;
    let d = input_tree();
    let card = tempfile::tempdir().unwrap();
    let mut stream = Vec::new();
    stream.extend_from_slice(&packet(EV_KEY, 0x139, 1));
    stream.extend_from_slice(&packet(EV_SYN, 0, 0));
    stream.extend_from_slice(&packet(EV_KEY, 0x139, 0));
    stream.extend_from_slice(&packet(EV_SYN, 0, 0));
    stream.extend_from_slice(&packet(slot::input::evdev::EV_ABS, 0x04, 2300));
    stream.extend_from_slice(&packet(slot::input::evdev::EV_ABS, 0x05, -3800));
    stream.extend_from_slice(&packet(EV_SYN, 0, 0));
    stream.extend_from_slice(&packet(slot::input::evdev::EV_ABS, 0x05, 0));
    stream.extend_from_slice(&packet(slot::input::evdev::EV_ABS, 0x04, 0));
    stream.extend_from_slice(&packet(EV_SYN, 0, 0));
    fs::write(d.path().join("dev/input/event1"), &stream).unwrap();

    let mut input = slot::input::DeviceInput::open_in_with(
        Keymap::BaseOs,
        true,
        &d.path().join("dev/input"),
        &d.path().join("sys/class/input"),
        card.path(),
        false,
    );
    let mut got = Vec::new();
    for _ in 0..50 {
        got.extend(input.poll(0));
        if got.len() >= 4 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(
        got,
        vec![
            RawEvent::Down(Btn::L3),
            RawEvent::Up(Btn::L3),
            RawEvent::Down(Btn::RStickUp),
            RawEvent::Up(Btn::RStickUp),
        ]
    );
}

#[test]
fn only_the_dual_stick_h700_skus_have_a_right_stick() {
    use slot::input::evdev::has_right_stick;
    for t in ["rg34xxsp", "rg35xxh", "rg35xxpro", "rg40xxh", "rgcubexx"] {
        assert!(has_right_stick(t), "{t}");
        assert!(Keymap::BaseOs.has_right_stick(t), "{t}");
        assert!(!Keymap::DsOs.has_right_stick(t), "{t}");
    }
    for t in [
        "rg40xxv",
        "rgsp",
        "rg35xxsp",
        "rg35xxplus",
        "rg34xx",
        "rg28xx",
        "",
    ] {
        assert!(!has_right_stick(t), "{t}");
        assert!(!Keymap::BaseOs.has_right_stick(t), "{t}");
    }
}

#[test]
fn right_stick_axes_are_traced_as_rsx_and_rsy_on_baseos() {
    let rsx = slot::input::trace::event_line(Keymap::BaseOs, "event1", 9, abs(0x04, 3000));
    assert!(rsx.contains("rsx"), "{rsx}");
    assert!(!rsx.contains("ignored"), "{rsx}");
    let rsy = slot::input::trace::event_line(Keymap::BaseOs, "event1", 9, abs(0x05, -3000));
    assert!(rsy.contains("rsy"), "{rsy}");
    assert!(!rsy.contains("ignored"), "{rsy}");
    let ds = slot::input::trace::event_line(Keymap::DsOs, "event1", 9, abs(0x04, 3000));
    assert!(ds.contains("ignored"), "{ds}");
}

#[test]
fn held_bits_map_to_buttons() {
    let mut bits = vec![0u8; 0x300 / 8 + 1];
    for code in [0x136u16, 0x137, 0x13a, 0x13b, 0x1ff] {
        bits[(code / 8) as usize] |= 1 << (code % 8);
    }
    let mut held = Keymap::BaseOs.held_from_bits(&bits);
    held.sort_by_key(|b| format!("{b:?}"));
    assert_eq!(held, [Btn::L2, Btn::R2, Btn::Select, Btn::Start]);
}

#[test]
fn an_unreadable_node_holds_nothing() {
    assert!(Keymap::BaseOs
        .held_keys(Path::new("/nonexistent/event9"))
        .is_empty());
}
