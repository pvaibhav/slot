use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use slot_store::Cart;

pub fn rom_crc(path: &Path) -> std::io::Result<u32> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = crc32fast::Hasher::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            return Ok(hasher.finalize());
        }
        hasher.update(&buf[..n]);
    }
}

const CRC_CACHE: &str = "Cache/art/crc.txt";

type Known = HashMap<String, (u64, u64, u32)>;

static KNOWN: Mutex<Option<HashMap<PathBuf, Known>>> = Mutex::new(None);

fn load(path: &Path) -> Known {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(parse_line)
        .collect()
}

fn with_known<T>(path: &Path, f: impl FnOnce(&mut Known) -> T) -> T {
    let mut all = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let known = all
        .get_or_insert_with(HashMap::new)
        .entry(path.to_path_buf())
        .or_insert_with(|| load(path));
    f(known)
}

pub fn cached_crc(root: &Path, rom: &Path) -> std::io::Result<u32> {
    let meta = std::fs::metadata(rom)?;
    let len = meta.len();
    let secs = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    let key = rom
        .strip_prefix(root)
        .unwrap_or(rom)
        .to_string_lossy()
        .into_owned();
    let path = root.join(CRC_CACHE);
    let hit = with_known(&path, |k| {
        k.get(&key)
            .filter(|&&(l, s, _)| l == len && s == secs)
            .map(|&(_, _, crc)| crc)
    });
    if let Some(crc) = hit {
        return Ok(crc);
    }
    let crc = rom_crc(rom)?;
    with_known(&path, |k| {
        let line = format!("{key}\t{len}\t{secs}\t{crc:08x}\n");
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?
            .write_all(line.as_bytes())?;
        k.insert(key, (len, secs, crc));
        Ok(crc)
    })
}

fn parse_line(line: &str) -> Option<(String, (u64, u64, u32))> {
    let mut parts = line.split('\t');
    let (Some(k), Some(l), Some(s), Some(c), None) = (
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
        parts.next(),
    ) else {
        return None;
    };
    let crc = u32::from_str_radix(c, 16).ok()?;
    Some((k.to_string(), (l.parse().ok()?, s.parse().ok()?, crc)))
}

pub fn missing_art(root: &Path) -> Vec<Cart> {
    slot_store::scan(root)
        .unwrap_or_default()
        .into_iter()
        .filter(|c| c.label.is_none())
        .collect()
}
