use std::collections::HashMap;
use std::path::Path;

use slot::web_install::install_web;

fn assets(files: &[(&str, &str)]) -> (Vec<u8>, HashMap<String, Vec<u8>>) {
    let list = files
        .iter()
        .map(|(path, body)| format!("{}  {path}\n", body.len()))
        .collect::<String>()
        .into_bytes();
    let map = files
        .iter()
        .map(|(p, b)| (format!("web/{p}"), b.as_bytes().to_vec()))
        .collect();
    (list, map)
}

fn run(root: &Path, list: &[u8], map: &HashMap<String, Vec<u8>>) -> bool {
    install_web(root, list, |p| map.get(p).cloned())
}

#[test]
fn the_web_page_is_copied_into_system_web() {
    let d = tempfile::tempdir().unwrap();
    let (list, map) = assets(&[("index.html", "<html>"), ("assets/app.js", "js")]);
    assert!(run(d.path(), &list, &map));
    let web = d.path().join("System/web");
    assert_eq!(
        std::fs::read_to_string(web.join("index.html")).unwrap(),
        "<html>"
    );
    assert_eq!(
        std::fs::read_to_string(web.join("assets/app.js")).unwrap(),
        "js"
    );
}

#[test]
fn the_same_list_is_not_copied_twice() {
    let d = tempfile::tempdir().unwrap();
    let (list, map) = assets(&[("index.html", "<html>")]);
    assert!(run(d.path(), &list, &map));
    std::fs::write(d.path().join("System/web/index.html"), "edited").unwrap();
    assert!(!run(d.path(), &list, &map));
    let page = std::fs::read_to_string(d.path().join("System/web/index.html")).unwrap();
    assert_eq!(page, "edited");
}

#[test]
fn a_new_list_copies_again() {
    let d = tempfile::tempdir().unwrap();
    let (list, map) = assets(&[("index.html", "<html>")]);
    run(d.path(), &list, &map);
    let (list, map) = assets(&[("index.html", "<html lang=en>")]);
    assert!(run(d.path(), &list, &map));
    let page = std::fs::read_to_string(d.path().join("System/web/index.html")).unwrap();
    assert_eq!(page, "<html lang=en>");
}

#[test]
fn a_missing_asset_leaves_the_stamp_unwritten_so_the_next_start_retries() {
    let d = tempfile::tempdir().unwrap();
    let (list, mut map) = assets(&[("index.html", "<html>"), ("a.js", "js")]);
    map.remove("web/a.js");
    assert!(!run(d.path(), &list, &map));
    map.insert("web/a.js".into(), b"js".to_vec());
    assert!(run(d.path(), &list, &map));
}
