use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

const DIVIDER: u32 = 0x0651_1044;
const TCON_DEBUG: u32 = 0x0651_10fc;
const PLL: u32 = 0x0300_1040;

const NORMAL_DIVIDER: u32 = 0xf000_000b;
const NORMAL_PLL: u32 = 0x8800_1703;
const HIGH_DIVIDER: u32 = 0xf000_000a;
const HIGH_PLL: u32 = 0x8800_2b03;

const PLL_LOCK_ENABLE: u32 = 1 << 29;
const PLL_LOCK: u32 = 1 << 28;

const SCANLINE_MASK: u32 = 0x0fff;
const VBLANK_ACTIVE_MIN: u32 = 20;
const VBLANK_WRAP_DROP: u32 = 10;
const VBLANK_MAX_LINE: u32 = 16;
const VBLANK_ATTEMPTS: usize = 3;
const VBLANK_POLLS: usize = 250;
const VBLANK_POLL_STEP: Duration = Duration::from_micros(100);

const PLL_LOCK_POLLS: usize = 250;
const PLL_POLL_STEP: Duration = Duration::from_micros(100);

const SETTLE_FRAMES: usize = 2;
const SCANOUT_POLLS: usize = 120;
const SCANOUT_POLL_STEP: Duration = Duration::from_micros(500);

pub(crate) struct PanelRefresh {
    dump: PathBuf,
    write: PathBuf,
    desired: Option<bool>,
}

impl PanelRefresh {
    pub(crate) fn probe(sysfs: &Path, target: &str) -> Option<Self> {
        let driver = match target {
            "rgsp" | "rg34xxsp" => b"rg34xxsp_v1\0".as_slice(),
            "rg34xx" => b"fog_fj035fhd05_v1\0".as_slice(),
            _ => return None,
        };
        let tree = sysfs.join("firmware/devicetree/base");
        let alias = fs::read(tree.join("aliases/lcd0")).ok()?;
        let aliases = alias.strip_suffix(&[0])?;
        let mut aliases = aliases.split(|&b| b == 0);
        let first = aliases.next()?;
        if first.is_empty() || aliases.any(|entry| entry != first) {
            return None;
        }
        let alias = std::str::from_utf8(first).ok()?;
        let relative = Path::new(alias.strip_prefix('/')?);
        if !relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
        {
            return None;
        }
        let panel = tree.join(relative);
        if fs::read(panel.join("lcd_driver_name")).ok()?.as_slice() != driver {
            return None;
        }
        for (name, expected) in [
            ("lcd_x", 720),
            ("lcd_y", 480),
            ("lcd_ht", 820),
            ("lcd_vt", 536),
            ("lcd_dclk_freq", 26),
        ] {
            let bytes = fs::read(panel.join(name)).ok()?;
            if u32::from_be_bytes(bytes.try_into().ok()?) != expected {
                return None;
            }
        }
        let dump = sysfs.join("class/sunxi_dump/dump");
        let write = sysfs.join("class/sunxi_dump/write");
        if !writable(&dump) || !writable(&write) {
            return None;
        }
        Some(PanelRefresh {
            dump,
            write,
            desired: None,
        })
    }

    pub(crate) fn set(&mut self, high: bool) -> bool {
        let mut sysfs = SysfsRegisters {
            dump: &self.dump,
            write: &self.write,
        };
        let result = apply(high, &mut sysfs);
        self.desired = Some(high && result.is_ok());
        match result {
            Ok(()) => true,
            Err(e) => {
                eprintln!("slot: refresh: {e}");
                false
            }
        }
    }

    pub(crate) fn resume(&mut self) {
        if let Some(high) = self.desired {
            self.set(high);
        }
    }

    pub(crate) fn enabled(&self) -> bool {
        self.desired.unwrap_or(false)
    }
}

trait Registers {
    fn read(&mut self, address: u32) -> io::Result<u32>;
    fn write(&mut self, address: u32, value: u32) -> io::Result<()>;
    fn sleep(&mut self, duration: Duration);
}

struct SysfsRegisters<'a> {
    dump: &'a Path,
    write: &'a Path,
}

impl Registers for SysfsRegisters<'_> {
    fn read(&mut self, address: u32) -> io::Result<u32> {
        fs::write(self.dump, format!("0x{address:08x},0x{address:08x}\n"))?;
        let raw = fs::read_to_string(self.dump)?;
        register_value(&raw).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("could not parse 0x{address:08x} from sunxi_dump"),
            )
        })
    }

    fn write(&mut self, address: u32, value: u32) -> io::Result<()> {
        fs::write(self.write, format!("0x{address:08x} 0x{value:08x}\n"))
    }

    fn sleep(&mut self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

fn writable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o222 != 0)
}

fn register_value(raw: &str) -> Option<u32> {
    u32::from_str_radix(raw.trim().strip_prefix("0x")?, 16).ok()
}

fn scanline(debug: u32) -> u32 {
    (debug >> 16) & SCANLINE_MASK
}

fn target_values(high: bool) -> (u32, u32) {
    if high {
        (HIGH_DIVIDER, HIGH_PLL)
    } else {
        (NORMAL_DIVIDER, NORMAL_PLL)
    }
}

fn wait_vblank(regs: &mut impl Registers) -> bool {
    for _ in 0..VBLANK_ATTEMPTS {
        let mut prev = None;
        for _ in 0..VBLANK_POLLS {
            let Ok(raw) = regs.read(TCON_DEBUG) else {
                return false;
            };
            let line = scanline(raw);
            if line >= VBLANK_ACTIVE_MIN {
                prev = Some(line);
                break;
            }
            regs.sleep(VBLANK_POLL_STEP);
        }
        let Some(mut prev) = prev else {
            return false;
        };
        for _ in 0..VBLANK_POLLS {
            let Ok(raw) = regs.read(TCON_DEBUG) else {
                return false;
            };
            let line = scanline(raw);
            if line + VBLANK_WRAP_DROP < prev {
                if line <= VBLANK_MAX_LINE {
                    return true;
                }
                break;
            }
            prev = line;
            regs.sleep(VBLANK_POLL_STEP);
        }
    }
    false
}

fn write_pll(target: u32, regs: &mut impl Registers) -> io::Result<()> {
    regs.write(PLL, target | PLL_LOCK_ENABLE)?;
    let mut locked = false;
    for _ in 0..PLL_LOCK_POLLS {
        match regs.read(PLL) {
            Ok(v) if v & PLL_LOCK != 0 => {
                locked = true;
                break;
            }
            Ok(_) => regs.sleep(PLL_POLL_STEP),
            Err(e) => {
                let _ = regs.write(PLL, target);
                return Err(e);
            }
        }
    }
    regs.write(PLL, target)?;
    if !locked {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("PLL 0x{target:08x} did not lock"),
        ));
    }
    Ok(())
}

fn verify_registers(high: bool, regs: &mut impl Registers) -> io::Result<()> {
    let (divider, pll) = target_values(high);
    for (address, expected) in [(DIVIDER, divider), (PLL, pll)] {
        if regs.read(address)? != expected {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("0x{address:08x} did not read back as 0x{expected:08x}"),
            ));
        }
    }
    Ok(())
}

fn verify_scanout(regs: &mut impl Registers) -> io::Result<()> {
    let mut wraps = 0usize;
    let mut saw_active = false;
    let mut prev = 0u32;
    for _ in 0..SCANOUT_POLLS {
        let line = scanline(regs.read(TCON_DEBUG)?);
        if saw_active && line + VBLANK_WRAP_DROP < prev {
            wraps += 1;
            if wraps >= SETTLE_FRAMES {
                return Ok(());
            }
            saw_active = false;
        } else if line >= VBLANK_ACTIVE_MIN {
            saw_active = true;
        }
        prev = line;
        regs.sleep(SCANOUT_POLL_STEP);
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "TCON0 scanline did not advance after refresh change",
    ))
}

fn restore_normal(regs: &mut impl Registers) {
    if let Err(e) = write_pll(NORMAL_PLL, regs) {
        eprintln!("slot: refresh: restoring 60 Hz at 0x{PLL:08x}: {e}");
    }
    if let Err(e) = regs.write(DIVIDER, NORMAL_DIVIDER) {
        eprintln!("slot: refresh: restoring 60 Hz at 0x{DIVIDER:08x}: {e}");
    }
    if let Err(e) = verify_registers(false, regs) {
        eprintln!("slot: refresh: verifying restored 60 Hz: {e}");
    }
    if let Err(e) = verify_scanout(regs) {
        eprintln!("slot: refresh: verifying 60 Hz scanout after rollback: {e}");
    }
}

fn apply(high: bool, regs: &mut impl Registers) -> io::Result<()> {
    let (divider, pll) = target_values(high);
    if regs.read(DIVIDER).ok() == Some(divider) && regs.read(PLL).ok() == Some(pll) {
        if !high {
            return Ok(());
        }
        return match verify_scanout(regs) {
            Ok(()) => Ok(()),
            Err(e) => {
                restore_normal(regs);
                Err(e)
            }
        };
    }
    if high {
        if !wait_vblank(regs) {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "TCON0 did not reach VBLANK before 120 Hz switch",
            ));
        }
    } else {
        let _ = wait_vblank(regs);
    }
    let result = (|| {
        if high {
            regs.write(DIVIDER, divider)?;
            write_pll(pll, regs)?;
        } else {
            write_pll(pll, regs)?;
            regs.write(DIVIDER, divider)?;
        }
        verify_registers(high, regs)?;
        if high {
            verify_scanout(regs)?;
        }
        Ok(())
    })();
    if result.is_err() {
        restore_normal(regs);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    struct FakeH700 {
        divider: u32,
        pll: u32,
        scanlines: VecDeque<u32>,
        last_line: Option<u32>,
        wrote: Vec<(u32, u32)>,
        wrote_lines: Vec<Option<u32>>,
        lock_succeeds: bool,
        fail_write_at: Option<usize>,
        fail_pll_write: bool,
        fail_tcon_read: bool,
        corrupt_verify_div: bool,
    }

    impl FakeH700 {
        fn at_normal(scanlines: impl IntoIterator<Item = u32>) -> Self {
            Self {
                divider: NORMAL_DIVIDER,
                pll: NORMAL_PLL,
                scanlines: scanlines.into_iter().collect(),
                last_line: None,
                wrote: Vec::new(),
                wrote_lines: Vec::new(),
                lock_succeeds: true,
                fail_write_at: None,
                fail_pll_write: false,
                fail_tcon_read: false,
                corrupt_verify_div: false,
            }
        }
    }

    impl Registers for FakeH700 {
        fn read(&mut self, address: u32) -> io::Result<u32> {
            match address {
                DIVIDER => Ok(if self.corrupt_verify_div && self.divider == HIGH_DIVIDER {
                    NORMAL_DIVIDER
                } else {
                    self.divider
                }),
                PLL => Ok(self.pll),
                TCON_DEBUG => {
                    if self.fail_tcon_read {
                        return Err(io::Error::other("TCON_DEBUG read failed"));
                    }
                    let line = self.scanlines.pop_front().unwrap_or(0);
                    self.last_line = Some(line);
                    Ok(line << 16)
                }
                _ => Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown reg")),
            }
        }

        fn write(&mut self, address: u32, value: u32) -> io::Result<()> {
            self.wrote.push((address, value));
            self.wrote_lines.push(self.last_line);
            if self.fail_write_at == Some(self.wrote.len()) {
                return Err(io::Error::other("injected write failure"));
            }
            if self.fail_pll_write && address == PLL {
                return Err(io::Error::other("PLL unavailable"));
            }
            match address {
                DIVIDER => self.divider = value,
                PLL => {
                    self.pll = if value & PLL_LOCK_ENABLE != 0 && self.lock_succeeds {
                        value | PLL_LOCK
                    } else {
                        value & !PLL_LOCK
                    };
                }
                _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown reg")),
            }
            Ok(())
        }

        fn sleep(&mut self, _: Duration) {}
    }

    fn running_frames() -> Vec<u32> {
        // Active line -> VBLANK wrap for pre-switch wait, then 2 full wraps for post-switch verify.
        vec![200, 480, 4, 40, 500, 6, 40, 500, 8]
    }

    #[test]
    fn already_at_target_skips_vblank_and_register_writes() {
        let mut hw = FakeH700::at_normal([]);
        apply(false, &mut hw).unwrap();
        assert!(hw.wrote.is_empty());
    }

    #[test]
    fn already_at_120_hz_verifies_scanout_and_rolls_back_if_stalled() {
        let mut live = FakeH700::at_normal([40, 500, 6, 40, 500, 8]);
        live.divider = HIGH_DIVIDER;
        live.pll = HIGH_PLL;
        apply(true, &mut live).unwrap();
        assert!(live.wrote.is_empty());

        let mut stalled = FakeH700::at_normal(std::iter::repeat_n(120, SCANOUT_POLLS + 5));
        stalled.divider = HIGH_DIVIDER;
        stalled.pll = HIGH_PLL;
        assert!(apply(true, &mut stalled).is_err());
        assert_eq!(
            stalled.wrote,
            [
                (PLL, NORMAL_PLL | PLL_LOCK_ENABLE),
                (PLL, NORMAL_PLL),
                (DIVIDER, NORMAL_DIVIDER),
            ]
        );
        assert_eq!(stalled.divider, NORMAL_DIVIDER);
        assert_eq!(stalled.pll, NORMAL_PLL);
    }

    #[test]
    fn missed_vblank_or_tcon_read_error_aborts_before_touching_registers() {
        let mut missed = FakeH700::at_normal(std::iter::repeat_n(200, VBLANK_POLLS * 4));
        assert!(apply(true, &mut missed).is_err());
        assert!(missed.wrote.is_empty());

        let mut err = FakeH700::at_normal([]);
        err.fail_tcon_read = true;
        assert!(apply(true, &mut err).is_err());
        assert!(err.wrote.is_empty());
    }

    #[test]
    fn vblank_retries_when_first_wrap_lands_past_blanking() {
        // First wrap lands at line 30 (> 16), retry catches line 4 (<= 16), then 2 settle wraps.
        let mut hw = FakeH700::at_normal([200, 500, 30, 200, 500, 4, 40, 500, 6, 40, 500, 8]);
        apply(true, &mut hw).unwrap();
        assert_eq!(hw.wrote_lines[0], Some(4));
        assert_eq!(hw.divider, HIGH_DIVIDER);
        assert_eq!(hw.pll, HIGH_PLL);
    }

    #[test]
    fn enabling_waits_for_vblank_lowers_divider_then_locks_pll_and_verifies_scanout() {
        let mut hw = FakeH700::at_normal(running_frames());
        apply(true, &mut hw).unwrap();
        assert_eq!(
            hw.wrote,
            [
                (DIVIDER, HIGH_DIVIDER),
                (PLL, HIGH_PLL | PLL_LOCK_ENABLE),
                (PLL, HIGH_PLL),
            ]
        );
        // First register write must happen right after scanline wrapped into VBLANK (<= 16).
        assert_eq!(hw.wrote_lines[0], Some(4));
        assert_eq!(hw.divider, HIGH_DIVIDER);
        assert_eq!(hw.pll, HIGH_PLL);
    }

    #[test]
    fn disabling_locks_pll_before_raising_divider() {
        let mut hw = FakeH700::at_normal([200, 500, 2]);
        hw.divider = HIGH_DIVIDER;
        hw.pll = HIGH_PLL;
        apply(false, &mut hw).unwrap();
        assert_eq!(
            hw.wrote,
            [
                (PLL, NORMAL_PLL | PLL_LOCK_ENABLE),
                (PLL, NORMAL_PLL),
                (DIVIDER, NORMAL_DIVIDER),
            ]
        );
        assert_eq!(hw.divider, NORMAL_DIVIDER);
        assert_eq!(hw.pll, NORMAL_PLL);
    }

    #[test]
    fn pll_lock_timeout_clears_lock_enable_and_rolls_back_to_60_hz() {
        let mut hw = FakeH700::at_normal([200, 500, 3]);
        hw.lock_succeeds = false;
        let result = apply(true, &mut hw);
        assert!(result.is_err());
        assert_eq!(
            hw.wrote,
            [
                (DIVIDER, HIGH_DIVIDER),
                (PLL, HIGH_PLL | PLL_LOCK_ENABLE),
                (PLL, HIGH_PLL),
                (PLL, NORMAL_PLL | PLL_LOCK_ENABLE),
                (PLL, NORMAL_PLL),
                (DIVIDER, NORMAL_DIVIDER),
            ]
        );
        assert_eq!(hw.divider, NORMAL_DIVIDER);
        assert_eq!(hw.pll, NORMAL_PLL);
    }

    #[test]
    fn stalled_tcon_scanout_rolls_back_to_60_hz() {
        // Pre-switch VBLANK succeeds, then scanline freezes at 120 after switching to 120 Hz,
        // then resumes scanning after rollback to 60 Hz.
        let mut lines = vec![200, 500, 4];
        lines.extend(std::iter::repeat_n(120, SCANOUT_POLLS));
        lines.extend([40, 500, 6, 40, 500, 8]);
        let mut hw = FakeH700::at_normal(lines);
        let result = apply(true, &mut hw);
        assert!(result.is_err());
        assert_eq!(
            hw.wrote,
            [
                (DIVIDER, HIGH_DIVIDER),
                (PLL, HIGH_PLL | PLL_LOCK_ENABLE),
                (PLL, HIGH_PLL),
                (PLL, NORMAL_PLL | PLL_LOCK_ENABLE),
                (PLL, NORMAL_PLL),
                (DIVIDER, NORMAL_DIVIDER),
            ]
        );
        assert_eq!(hw.divider, NORMAL_DIVIDER);
        assert_eq!(hw.pll, NORMAL_PLL);
    }

    #[test]
    fn a_partial_enable_restores_both_normal_registers() {
        let mut hw = FakeH700::at_normal(running_frames());
        hw.fail_write_at = Some(2);
        let result = apply(true, &mut hw);
        assert!(result.is_err());
        assert_eq!(
            hw.wrote,
            [
                (DIVIDER, HIGH_DIVIDER),
                (PLL, HIGH_PLL | PLL_LOCK_ENABLE),
                (PLL, NORMAL_PLL | PLL_LOCK_ENABLE),
                (PLL, NORMAL_PLL),
                (DIVIDER, NORMAL_DIVIDER),
            ]
        );
    }

    #[test]
    fn a_readback_mismatch_restores_and_checks_normal_refresh() {
        let mut hw = FakeH700::at_normal(running_frames());
        hw.corrupt_verify_div = true;
        let result = apply(true, &mut hw);
        assert!(result.is_err());
        assert_eq!(hw.divider, NORMAL_DIVIDER);
        assert_eq!(hw.pll, NORMAL_PLL);
    }

    #[test]
    fn the_kernel_dump_contains_one_hex_value() {
        assert_eq!(register_value("0xf000000a\n"), Some(0xf000_000a));
        assert_eq!(register_value("0x88002b03\n"), Some(0x8800_2b03));
        assert_eq!(register_value("0x06511044,0x06511044\n"), None);
        assert_eq!(register_value(""), None);
    }

    #[test]
    fn rollback_still_restores_the_divider_if_restoring_the_pll_fails() {
        let mut hw = FakeH700::at_normal(running_frames());
        hw.fail_pll_write = true;
        let result = apply(true, &mut hw);
        assert!(result.is_err());
        assert_eq!(hw.wrote.last(), Some(&(DIVIDER, NORMAL_DIVIDER)));
    }
}
