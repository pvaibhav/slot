use std::path::Path;

const RELEASE: &str = "/etc/baseos-release";
const IS_DSOS: &str = "IS_DSOS";

pub fn is_dsos() -> bool {
    is_dsos_flag(var(IS_DSOS).as_deref())
}

pub fn is_dsos_in(env: Option<String>, release: &Path) -> bool {
    is_dsos_flag(var_in(IS_DSOS, env, release).as_deref())
}

pub fn is_dsos_flag(flag: Option<&str>) -> bool {
    flag == Some("1")
}

pub fn var(key: &str) -> Option<String> {
    var_in(key, std::env::var(key).ok(), Path::new(RELEASE))
}

pub fn var_in(key: &str, env: Option<String>, release: &Path) -> Option<String> {
    env.or_else(|| lookup(&std::fs::read_to_string(release).ok()?, key))
}

pub fn lookup(release: &str, key: &str) -> Option<String> {
    release.lines().find_map(|line| {
        let (k, v) = line.trim().split_once('=')?;
        (k == key).then(|| v.trim_matches('"').to_string())
    })
}
