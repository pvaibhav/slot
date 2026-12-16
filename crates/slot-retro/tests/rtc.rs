use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use slot_retro::{ButtonMask, LibretroCore, RetroCore};

const SRAM: usize = 0x8000;

fn mbc3_rtc_rom() -> Vec<u8> {
    let mut rom = vec![0u8; 0x8000];
    rom[0x100..0x104].copy_from_slice(&[0x00, 0xC3, 0x50, 0x01]);
    const LOGO: [u8; 48] = [
        0xCE, 0xED, 0x66, 0x66, 0xCC, 0x0D, 0x00, 0x0B, 0x03, 0x73, 0x00, 0x83, 0x00, 0x0C, 0x00,
        0x0D, 0x00, 0x08, 0x11, 0x1F, 0x88, 0x89, 0x00, 0x0E, 0xDC, 0xCC, 0x6E, 0xE6, 0xDD, 0xDD,
        0xD9, 0x99, 0xBB, 0xBB, 0x67, 0x63, 0x6E, 0x0E, 0xEC, 0xCC, 0xDD, 0xDC, 0x99, 0x9F, 0xBB,
        0xB9, 0x33, 0x3E,
    ];
    rom[0x104..0x134].copy_from_slice(&LOGO);
    rom[0x134..0x13C].copy_from_slice(b"RTCPROBE");
    rom[0x143] = 0x80;
    rom[0x147] = 0x10;
    rom[0x148] = 0x00;
    rom[0x149] = 0x03;
    let mut chk = 0u8;
    for &b in &rom[0x134..=0x14C] {
        chk = chk.wrapping_sub(b).wrapping_sub(1);
    }
    rom[0x14D] = chk;

    #[rustfmt::skip]
    let code: &[u8] = &[
        0x3E, 0x0A,
        0xEA, 0x00, 0x00,
        0xAF,
        0xEA, 0x00, 0x60,
        0x3C,
        0xEA, 0x00, 0x60,
        0x3E, 0x08, 0xEA, 0x00, 0x40, 0xFA, 0x00, 0xA0, 0x47,
        0x3E, 0x09, 0xEA, 0x00, 0x40, 0xFA, 0x00, 0xA0, 0x4F,
        0x3E, 0x0A, 0xEA, 0x00, 0x40, 0xFA, 0x00, 0xA0, 0x57,
        0x3E, 0x0B, 0xEA, 0x00, 0x40, 0xFA, 0x00, 0xA0, 0x5F,
        0x3E, 0x0C, 0xEA, 0x00, 0x40, 0xFA, 0x00, 0xA0, 0x67,
        0xAF, 0xEA, 0x00, 0x40,
        0x78, 0xEA, 0x00, 0xA0,
        0x79, 0xEA, 0x01, 0xA0,
        0x7A, 0xEA, 0x02, 0xA0,
        0x7B, 0xEA, 0x03, 0xA0,
        0x7C, 0xEA, 0x04, 0xA0,
        0xC3, 0x55, 0x01,
    ];
    rom[0x150..0x150 + code.len()].copy_from_slice(code);
    rom
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn regs_to_secs(regs: [u8; 5]) -> u64 {
    let days = u64::from(regs[3]) | (u64::from(regs[4] & 1) << 8);
    u64::from(regs[0]) + 60 * u64::from(regs[1]) + 3_600 * u64::from(regs[2]) + 86_400 * days
}

fn mgba_sav_at(regs: [u32; 5], saved_at: u64) -> Vec<u8> {
    let mut sav = vec![0u8; SRAM];
    for r in regs.iter().chain(regs.iter()) {
        sav.extend_from_slice(&r.to_le_bytes());
    }
    sav.extend_from_slice(&saved_at.to_le_bytes());
    sav
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn run_rtc_probe(
    dylib: &Path,
    rom: &Path,
    sav: &[u8],
    resume: Option<&[u8]>,
    frames: usize,
) -> ([u8; 5], Vec<u8>, Vec<u8>) {
    let dir = tempfile::tempdir().unwrap();
    let mut core = LibretroCore::open_with(dylib, dir.path(), dir.path()).unwrap();
    core.set_option("arq_gba_clock_source", "real");
    core.set_option("arq_gba_gb_boot_rom", "disabled");
    core.load(rom).unwrap();
    core.load_save_ram(sav).unwrap();
    if let Some(state) = resume {
        core.unserialize(state).unwrap();
    }
    for _ in 0..frames {
        core.run_frame(ButtonMask::default());
    }
    let out_sav = core.save_ram().unwrap();
    let out_state = core.serialize().unwrap();
    let mut regs = [0u8; 5];
    regs.copy_from_slice(&out_sav[..5]);
    (regs, out_sav, out_state)
}

#[test]
fn gbc_rtc_advances_across_resume_and_armgba_to_mgba_transfer() {
    let dir = tempfile::tempdir().unwrap();
    let rom = dir.path().join("rtc.gbc");
    std::fs::write(&rom, mbc3_rtc_rom()).unwrap();

    let ext = std::env::consts::DLL_EXTENSION;
    let mgba = repo_root().join(format!("vendor/mgba_libretro.{ext}"));
    if !mgba.exists() {
        eprintln!("no host mGBA core, skipping");
        return;
    }

    let now = unix_now();
    let sav_2h_ago = mgba_sav_at([5, 4, 3, 1, 0], now - 7_200);
    let (m_cold, m_sav, m_state) = run_rtc_probe(&mgba, &rom, &sav_2h_ago, None, 120);
    let expected_start = regs_to_secs([5, 4, 5, 1, 0]);
    assert!(
        regs_to_secs(m_cold).abs_diff(expected_start) <= 4,
        "mGBA cold boot did not advance 2h: {m_cold:?}"
    );

    let armgba = std::env::var_os("TEST_ARMGBA_DYLIB")
        .map(PathBuf::from)
        .unwrap_or_else(|| repo_root().join(format!("vendor/armgba_libretro.{ext}")));
    let a_first = armgba.exists().then(|| {
        let r = run_rtc_probe(&armgba, &rom, &sav_2h_ago, None, 120);
        assert!(
            regs_to_secs(r.0).abs_diff(expected_start) <= 4,
            "armGBA cold boot did not advance 2h: {:?}",
            r.0
        );
        r
    });

    std::thread::sleep(std::time::Duration::from_secs(3));

    let (m_resumed, _, _) = run_rtc_probe(&mgba, &rom, &m_sav, Some(&m_state), 120);
    let m_delta = regs_to_secs(m_resumed).saturating_sub(regs_to_secs(m_cold));
    assert!(
        m_delta >= 2,
        "mGBA resume did not advance RTC: before={m_cold:?} after={m_resumed:?}"
    );

    if let Some((a_cold, a_sav, a_state)) = a_first {
        let (a_resumed, _, _) = run_rtc_probe(&armgba, &rom, &a_sav, Some(&a_state), 120);
        let a_delta = regs_to_secs(a_resumed).saturating_sub(regs_to_secs(a_cold));
        assert!(
            a_delta >= 2,
            "armGBA resume did not advance RTC: before={a_cold:?} after={a_resumed:?}"
        );

        let mut backdated = a_sav.clone();
        for off in [0usize, 12, 40] {
            let v = u64::from_le_bytes(backdated[SRAM + off..SRAM + off + 8].try_into().unwrap())
                - 3_600;
            backdated[SRAM + off..SRAM + off + 8].copy_from_slice(&v.to_le_bytes());
        }
        let (m_from_a, m_from_a_sav, _) = run_rtc_probe(&mgba, &rom, &backdated, None, 120);
        let expected_from_a = regs_to_secs(a_cold) + 3_600;
        assert!(
            regs_to_secs(m_from_a).abs_diff(expected_from_a) <= 10,
            "mGBA from armGBA sav did not preserve RTC: got={m_from_a:?} expected~={expected_from_a}s"
        );
        assert_ne!(&m_from_a_sav[SRAM + 8..SRAM + 12], b"aGBm");

        let mut bogus_tail = vec![0u8; SRAM + 80];
        bogus_tail[SRAM..SRAM + 8].copy_from_slice(&1u64.to_le_bytes());
        let (a_bogus_resumed, _, _) =
            run_rtc_probe(&armgba, &rom, &bogus_tail, Some(&a_state), 120);
        assert!(
            regs_to_secs(a_bogus_resumed).abs_diff(regs_to_secs(a_cold)) <= 5,
            "unreadable rtc tail clobbered resume clock: got={a_bogus_resumed:?} expected~={a_cold:?}"
        );
    }
}
