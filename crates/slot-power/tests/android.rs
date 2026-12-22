use slot_power::{AndroidPlatform, Battery, Charge, Platform};

fn battery_at(sysfs: &std::path::Path, capacity: &str, status: &str) {
    let dir = sysfs.join("class/power_supply/battery");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("type"), "Battery\n").unwrap();
    std::fs::write(dir.join("capacity"), capacity).unwrap();
    std::fs::write(dir.join("status"), status).unwrap();
}

#[test]
fn reads_the_battery_when_sysfs_has_it() {
    let root = tempfile::tempdir().unwrap();
    let sysfs = tempfile::tempdir().unwrap();
    battery_at(sysfs.path(), "73\n", "Charging\n");
    let p = AndroidPlatform::new(root.path().to_path_buf(), sysfs.path().to_path_buf());
    assert_eq!(
        p.battery(),
        Some(Battery {
            percent: 73,
            charge: Charge::Charging
        })
    );
    assert_eq!(p.charge(), Charge::Charging);
}

#[test]
fn no_battery_is_none() {
    let root = tempfile::tempdir().unwrap();
    let sysfs = tempfile::tempdir().unwrap();
    let p = AndroidPlatform::new(root.path().to_path_buf(), sysfs.path().to_path_buf());
    assert_eq!(p.battery(), None);
    assert_eq!(p.charge(), Charge::Unknown);
}

#[test]
fn the_card_log_is_under_logs() {
    let root = tempfile::tempdir().unwrap();
    let sysfs = tempfile::tempdir().unwrap();
    let p = AndroidPlatform::new(root.path().to_path_buf(), sysfs.path().to_path_buf());
    assert_eq!(p.card_log(), Some(root.path().join("Logs/slot.log")));
    assert_eq!(p.root(), root.path());
}

#[test]
fn a_battery_reader_wins_over_sysfs() {
    let root = tempfile::tempdir().unwrap();
    let sysfs = tempfile::tempdir().unwrap();
    battery_at(sysfs.path(), "10\n", "Discharging\n");
    let p = AndroidPlatform::new(root.path().to_path_buf(), sysfs.path().to_path_buf())
        .with_battery(Box::new(|| {
            Some(Battery {
                percent: 88,
                charge: Charge::Full,
            })
        }));
    assert_eq!(p.battery().map(|b| b.percent), Some(88));
    assert_eq!(p.charge(), Charge::Full);
}

#[test]
fn a_volume_setter_receives_the_level() {
    let root = tempfile::tempdir().unwrap();
    let sysfs = tempfile::tempdir().unwrap();
    let got = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let sink = got.clone();
    let mut p = AndroidPlatform::new(root.path().to_path_buf(), sysfs.path().to_path_buf())
        .with_volume(Box::new(move |v| sink.lock().unwrap().push(v)));
    p.set_volume(40);
    assert_eq!(*got.lock().unwrap(), vec![40]);
}

#[test]
fn the_online_check_is_asked_at_most_once_a_second() {
    let root = tempfile::tempdir().unwrap();
    let sysfs = tempfile::tempdir().unwrap();
    let asked = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = asked.clone();
    let p = AndroidPlatform::new(root.path().to_path_buf(), sysfs.path().to_path_buf())
        .with_online(Box::new(move || {
            count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            true
        }));
    for _ in 0..50 {
        assert_eq!(p.online(), Some(true));
    }
    assert_eq!(asked.load(std::sync::atomic::Ordering::Relaxed), 1);
}

#[test]
fn without_a_check_android_leaves_it_to_slot() {
    let root = tempfile::tempdir().unwrap();
    let sysfs = tempfile::tempdir().unwrap();
    let p = AndroidPlatform::new(root.path().to_path_buf(), sysfs.path().to_path_buf());
    assert_eq!(p.online(), None);
}
