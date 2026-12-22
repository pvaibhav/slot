use std::fs;
use std::path::Path;

const STAMP: &str = ".list";

pub fn install_web(root: &Path, list: &[u8], read: impl Fn(&str) -> Option<Vec<u8>>) -> bool {
    let dir = root.join("System").join("web");
    let stamp = dir.join(STAMP);
    if fs::read(&stamp).ok().as_deref() == Some(list) {
        return false;
    }
    for line in String::from_utf8_lossy(list).lines() {
        let Some((_, path)) = line.split_once("  ") else {
            continue;
        };
        if path.split('/').any(|part| part.is_empty() || part == "..") {
            return false;
        }
        let Some(bytes) = read(&format!("web/{path}")) else {
            return false;
        };
        let dest = dir.join(path);
        if let Some(parent) = dest.parent() {
            if fs::create_dir_all(parent).is_err() {
                return false;
            }
        }
        if fs::write(&dest, bytes).is_err() {
            return false;
        }
    }
    fs::write(stamp, list).is_ok()
}
