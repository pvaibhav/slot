use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::storage::{self, Auth, Config, Game, Store, Unlock};
use crate::{Notice, Status, SyncStatus};

const API: &str = "https://retroachievements.org/dorequest.php";
const VERSION: &str = "12.2.1";

pub(crate) struct Load {
    pub generation: u64,
    pub path: PathBuf,
}

pub(crate) struct Prepared {
    pub generation: u64,
    pub hash: String,
    pub game: Game,
    pub unlocked: BTreeSet<u32>,
    pub cached: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    Network,
    Rejected,
    Authentication,
    Invalid,
}

pub(crate) trait Transport {
    fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, Failure>;
    fn badge(&mut self, _name: &str) -> Result<Vec<u8>, Failure> {
        Err(Failure::Invalid)
    }
    fn reset(&mut self) {}
}

fn classify_transport_error(err: ureq::Error) -> Failure {
    match err {
        ureq::Error::Io(_)
        | ureq::Error::Timeout(_)
        | ureq::Error::ConnectionFailed
        | ureq::Error::HostNotFound
        | ureq::Error::Tls(_)
        | ureq::Error::BodyStalled => Failure::Network,
        _ => Failure::Invalid,
    }
}

fn classify_http_error(err: ureq::Error) -> Failure {
    match err {
        ureq::Error::StatusCode(code) if (400..500).contains(&code) => Failure::Invalid,
        ureq::Error::StatusCode(_) => Failure::Network,
        other => classify_transport_error(other),
    }
}

pub(crate) struct Http(ureq::Agent);

impl Http {
    pub(crate) fn new() -> Self {
        Self(
            ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(5)))
                .max_redirects(0)
                .user_agent(concat!(
                    "slot/",
                    env!("CARGO_PKG_VERSION"),
                    " rcheevos/12.2.1"
                ))
                .build()
                .into(),
        )
    }
}

impl Transport for Http {
    fn badge(&mut self, name: &str) -> Result<Vec<u8>, Failure> {
        crate::badges::path(std::path::Path::new(""), name).ok_or(Failure::Invalid)?;
        self.0
            .get(format!(
                "https://media.retroachievements.org/Badge/{name}.png"
            ))
            .call()
            .map_err(classify_http_error)?
            .body_mut()
            .with_config()
            .limit(crate::badges::MAX_BYTES)
            .read_to_vec()
            .map_err(classify_transport_error)
    }
    fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, Failure> {
        self.post_to(API, fields)
    }
    fn reset(&mut self) {
        *self = Self::new();
    }
}

impl Http {
    fn post_to(&mut self, url: &str, fields: &[(&str, String)]) -> Result<Value, Failure> {
        let form: Vec<_> = fields.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let mut response = self
            .0
            .post(url)
            .send_form(form)
            .map_err(|_| Failure::Network)?;
        // Read bounded bytes before parsing JSON so mid-stream I/O resets classify as Network.
        let bytes = response
            .body_mut()
            .with_config()
            .limit(8 * 1024 * 1024)
            .read_to_vec()
            .map_err(classify_transport_error)?;
        serde_json::from_slice(&bytes).map_err(|_| Failure::Invalid)
    }
}

fn success(value: Value) -> Result<Value, Failure> {
    if value.get("Success") == Some(&Value::Bool(true)) {
        Ok(value)
    } else {
        Err(Failure::Rejected)
    }
}

fn call(
    http: &mut impl Transport,
    auth: &Auth,
    request: &str,
    extra: &[(&str, String)],
) -> Result<Value, Failure> {
    let mut fields = vec![
        ("r", request.into()),
        ("u", auth.username.clone()),
        ("t", auth.token.clone()),
    ];
    fields.extend_from_slice(extra);
    success(http.call(&fields)?)
}

fn login(
    http: &mut impl Transport,
    config: &Config,
    remembered: Option<&Auth>,
) -> Result<Auth, Failure> {
    let mut fields = vec![("r", "login2".into()), ("u", config.username.clone())];
    if !config.token.is_empty() {
        fields.push(("t", config.token.clone()));
    } else if let Some(auth) = remembered {
        fields.push(("t", auth.token.clone()));
    } else {
        fields.push(("p", config.password.clone()));
    }
    let response = match http.call(&fields).and_then(success) {
        Err(Failure::Rejected) if config.token.is_empty() && !config.password.is_empty() => {
            // A remembered token can expire. An explicitly supplied password can renew it.
            success(http.call(&[
                ("r", "login2".into()),
                ("u", config.username.clone()),
                ("p", config.password.clone()),
            ])?)?
        }
        result => result?,
    };
    let username = response["User"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(Failure::Invalid)?;
    let token = response["Token"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(Failure::Invalid)?;
    Ok(Auth {
        username: username.into(),
        token: token.into(),
    })
}

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Matches rc_api_init_award_achievement_request, including the original unlock age.
pub(crate) fn award(
    http: &mut impl Transport,
    auth: &Auth,
    unlock: &Unlock,
    now: u64,
) -> Result<(), Failure> {
    let age = now
        .saturating_sub(unlock.earned_at)
        .min(u64::from(u32::MAX));
    let mut signature = format!("{}{}0", unlock.id, auth.username);
    if age > 0 {
        signature.push_str(&format!("{}{age}", unlock.id));
    }
    let mut extra = vec![
        ("a", unlock.id.to_string()),
        ("h", "0".into()),
        ("m", unlock.hash.clone()),
        ("v", format!("{:x}", md5::compute(signature))),
    ];
    if age > 0 {
        extra.push(("o", age.to_string()));
    }
    let mut fields = vec![
        ("r", "awardachievement".into()),
        ("u", auth.username.clone()),
        ("t", auth.token.clone()),
    ];
    fields.extend(extra);
    let response = http.call(&fields)?;
    // A retry after a lost response may say the server already has this unlock.
    if response["Success"] == true
        || response["Error"]
            .as_str()
            .is_some_and(|s| s.starts_with("User already has"))
    {
        Ok(())
    } else {
        Err(Failure::Rejected)
    }
}

fn unlocked(response: &Value) -> Result<BTreeSet<u32>, Failure> {
    let mut ids = BTreeSet::new();
    for field in ["Unlocks", "HardcoreUnlocks"] {
        // Like rc_api_process_start_session_response, accept omitted empty lists.
        if response[field].is_null() {
            continue;
        }
        let entries = response[field].as_array().ok_or(Failure::Invalid)?;
        for entry in entries {
            let id = entry["ID"]
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or(Failure::Invalid)?;
            ids.insert(id);
        }
    }
    Ok(ids)
}

struct Active {
    generation: u64,
    hash: String,
    ready: bool,
    online: bool,
    last_ping: Instant,
}

fn prefetch(
    http: &mut impl Transport,
    auth: &Auth,
    dir: &std::path::Path,
    store: &Mutex<Store>,
    hash: &str,
    just_acked: Option<u32>,
) -> Result<Game, Failure> {
    let resolved = call(http, auth, "gameid", &[("m", hash.into())])?;
    let id = resolved["GameID"].as_u64().ok_or(Failure::Invalid)?;
    let (game, ids) = if id == 0 {
        (
            Game {
                presence: String::new(),
                id: 0,
                console: 5,
                title: "No achievements for this ROM".into(),
                achievements: vec![],
            },
            BTreeSet::new(),
        )
    } else {
        let patch = call(http, auth, "patch", &[("g", id.to_string())])?;
        let game: Game =
            serde_json::from_value(patch["PatchData"].clone()).map_err(|_| Failure::Invalid)?;
        if !game.supported_console() || u64::from(game.id) != id {
            return Err(Failure::Invalid);
        }
        let unlocks = call(
            http,
            auth,
            "unlocks",
            &[("g", id.to_string()), ("h", "0".into())],
        )?;
        let ids: BTreeSet<u32> =
            serde_json::from_value(unlocks["UserUnlocks"].clone()).map_err(|_| Failure::Invalid)?;
        (game, ids)
    };
    storage::write(&dir.join(format!("{hash}.json")), &(&game, &ids))
        .map_err(|_| Failure::Invalid)?;
    if id != 0 {
        store
            .lock()
            .unwrap()
            .reconcile(hash, &game, &ids, just_acked)
            .map_err(|_| Failure::Invalid)?;
    }
    Ok(game)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run(
    root: PathBuf,
    config: Config,
    store: Arc<Mutex<Store>>,
    loads: mpsc::Receiver<Option<Load>>,
    prepared: mpsc::Sender<Prepared>,
    notices: mpsc::Sender<Notice>,
    status: Arc<Status>,
    mut http: impl Transport,
) {
    let dir = store.lock().unwrap().dir.clone();
    let mut auth: Option<Auth> = storage::read(&dir.join("auth.json")).ok();
    let mut verified = false;
    let mut active: Option<Active> = None;
    let mut next_attempt = Instant::now();
    let mut delay = 30;
    let mut warned = false;
    let mut last_award = 0;
    let mut library = crate::library::pending(&root, &dir, now());
    let mut library_total = library.len();
    let mut library_failed = false;
    let mut rescanned = Instant::now();
    let mut badges = crate::badges::Queue::new(&dir);
    loop {
        match loads.recv_timeout(Duration::from_millis(200)) {
            Ok(mut load) => {
                while let Ok(newer) = loads.try_recv() {
                    load = newer;
                }
                badges.clear();
                active = load.and_then(|load| {
                    // GB/GBC/GBA identification is the MD5 of the uncompressed ROM.
                    // File I/O and hashing happen here, never on the emulator/UI threads.
                    let hash = crate::library::hash(&dir, &load.path).ok()?;
                    // This may have indexed a renamed ROM; the shelf can seal it.
                    status
                        .cached
                        .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                    let mut game = Active {
                        generation: load.generation,
                        hash,
                        ready: false,
                        online: false,
                        last_ping: Instant::now(),
                    };
                    if auth.is_some() {
                        let cache = dir.join(format!("{}.json", game.hash));
                        if let Ok((data, ids)) = storage::read::<(Game, BTreeSet<u32>)>(&cache) {
                            if data.supported_console() {
                                if config.badges {
                                    let skip = unlocked_ids(&ids, &store);
                                    badges.enqueue(&data, &skip);
                                }
                                let _ = prepared.send(Prepared {
                                    generation: game.generation,
                                    hash: game.hash.clone(),
                                    game: data,
                                    unlocked: ids,
                                    cached: true,
                                });
                                game.ready = true;
                            }
                        }
                    }
                    Some(game)
                });
                next_attempt = Instant::now();
                warned = false;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        // Metadata preparation and badge downloads each occupy half of a cache refresh.
        status.pending.store(
            !library.is_empty()
                || library_failed
                || badges.pending()
                || store.lock().unwrap().unlocks.values().any(|u| !u.synced)
                || active.as_ref().is_some_and(|game| !game.ready),
            std::sync::atomic::Ordering::Release,
        );
        status.progress.store(
            cache_progress(
                library_total,
                library.len(),
                badges.pending(),
                badges.percent(),
            )
            .map_or(0, |percent| percent + 1),
            std::sync::atomic::Ordering::Release,
        );
        if status
            .reconnect
            .swap(false, std::sync::atomic::Ordering::AcqRel)
        {
            next_attempt = Instant::now();
            delay = 30;
            http.reset();
            badges.retry_now();
            if library_failed {
                library = crate::library::pending(&root, &dir, now());
                library_total = library.len();
                library_failed = false;
                rescanned = Instant::now();
            }
        }
        if Instant::now() < next_attempt {
            continue;
        }
        if rescanned.elapsed() >= Duration::from_secs(300) {
            library = crate::library::pending(&root, &dir, now());
            library_total = library.len();
            library_failed = false;
            rescanned = Instant::now();
        }
        if !verified
            || !library.is_empty()
            || (badges.pending() && !badges.waiting())
            || store.lock().unwrap().unlocks.values().any(|u| !u.synced)
            || active.as_ref().is_some_and(|game| {
                !game.online || (game.ready && game.last_ping.elapsed() >= Duration::from_secs(120))
            })
        {
            status.set(SyncStatus::Syncing);
        }
        let result = (|| -> Result<(), Failure> {
            if !verified {
                let logged_in = login(&mut http, &config, auth.as_ref()).map_err(|e| {
                    if e == Failure::Rejected {
                        Failure::Authentication
                    } else {
                        e
                    }
                })?;
                storage::write(&dir.join("auth.json"), &logged_in).map_err(|_| Failure::Invalid)?;
                auth = Some(logged_in);
                verified = true;
            }
            let auth = auth.as_ref().ok_or(Failure::Invalid)?;
            // Rotate through pending awards so one rejected/deleted achievement does not
            // prevent other games from syncing or the library from being prepared.
            let mut deferred_error = None;
            let mut just_acked = None;
            let pending = {
                let store = store.lock().unwrap();
                store
                    .unlocks
                    .range((
                        std::ops::Bound::Excluded(last_award),
                        std::ops::Bound::Unbounded,
                    ))
                    .map(|(_, u)| u)
                    .find(|u| !u.synced)
                    .or_else(|| store.unlocks.values().find(|u| !u.synced))
                    .cloned()
            };
            if let Some(unlock) = pending {
                last_award = unlock.id;
                match award(&mut http, auth, &unlock, now()) {
                    Ok(()) => {
                        let mut store = store.lock().unwrap();
                        store.ack(unlock.id).map_err(|_| Failure::Invalid)?;
                        just_acked = Some(unlock.id);
                        if store.unlocks.values().all(|u| u.synced) {
                            let _ = notices.send(Notice::status(0, "Achievements synced"));
                        }
                    }
                    Err(Failure::Network) => return Err(Failure::Network),
                    Err(error) => deferred_error = Some(error),
                }
            }
            if let Some(game) = active.as_mut() {
                if !game.online {
                    let resolved = call(&mut http, auth, "gameid", &[("m", game.hash.clone())])?;
                    let id = resolved["GameID"].as_u64().ok_or(Failure::Invalid)?;
                    if id == 0 {
                        badges.clear();
                        let _ = notices.send(Notice::status(
                            game.generation,
                            "No achievements for this ROM",
                        ));
                        game.online = true;
                        game.ready = false;
                    } else {
                        let patch = call(&mut http, auth, "patch", &[("g", id.to_string())])?;
                        let data: Game = serde_json::from_value(patch["PatchData"].clone())
                            .map_err(|_| Failure::Invalid)?;
                        if !data.supported_console() || u64::from(data.id) != id {
                            return Err(Failure::Invalid);
                        }
                        let session = call(
                            &mut http,
                            auth,
                            "startsession",
                            &[
                                ("g", id.to_string()),
                                ("h", "0".into()),
                                ("m", game.hash.clone()),
                                ("l", VERSION.into()),
                            ],
                        )?;
                        let ids = unlocked(&session)?;
                        storage::write(&dir.join(format!("{}.json", game.hash)), &(&data, &ids))
                            .map_err(|_| Failure::Invalid)?;
                        store
                            .lock()
                            .unwrap()
                            .reconcile(&game.hash, &data, &ids, just_acked)
                            .map_err(|_| Failure::Invalid)?;
                        status
                            .cached
                            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                        badges.clear();
                        if config.badges {
                            let skip = unlocked_ids(&ids, &store);
                            badges.enqueue(&data, &skip);
                        }
                        ping(&mut http, auth, &status, game, &data)?;
                        let _ = prepared.send(Prepared {
                            generation: game.generation,
                            hash: game.hash.clone(),
                            game: data,
                            unlocked: ids,
                            cached: false,
                        });
                        game.ready = true;
                        game.online = true;
                        game.last_ping = Instant::now();
                    }
                } else if game.ready && game.last_ping.elapsed() >= Duration::from_secs(120) {
                    let cached: (Game, BTreeSet<u32>) =
                        storage::read(&dir.join(format!("{}.json", game.hash)))
                            .map_err(|_| Failure::Invalid)?;
                    ping(&mut http, auth, &status, game, &cached.0)?;
                    game.last_ping = Instant::now();
                }
            }
            // One ROM per pass, with a one-second gap. Prefetch uses `unlocks`, not
            // `startsession`, so preparing a library doesn't claim the user played it.
            if let Some(path) = library.front() {
                if let Ok(hash) = crate::library::hash(&dir, path) {
                    status
                        .cached
                        .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                    match prefetch(&mut http, auth, &dir, &store, &hash, just_acked) {
                        Ok(_game) => {
                            crate::library::checked(&dir, path, now());
                            status
                                .cached
                                .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                        }
                        Err(Failure::Network) => return Err(Failure::Network),
                        Err(error) => {
                            library_failed = true;
                            deferred_error = Some(error);
                        }
                    }
                } else {
                    library_failed = true;
                }
                // Removed/unreadable ROMs are reconsidered on the next library scan.
                library.pop_front();
                if library.is_empty() && !library_failed && !badges.pending() {
                    let _ = notices.send(Notice::status(0, "Offline achievement cache ready"));
                }
            }
            badges.step(&mut http);
            deferred_error.map_or(Ok(()), Err)
        })();
        status.pending.store(
            !library.is_empty()
                || library_failed
                || badges.pending()
                || store.lock().unwrap().unlocks.values().any(|u| !u.synced)
                || active.as_ref().is_some_and(|game| !game.ready),
            std::sync::atomic::Ordering::Release,
        );
        status.progress.store(
            cache_progress(
                library_total,
                library.len(),
                badges.pending(),
                badges.percent(),
            )
            .map_or(0, |percent| percent + 1),
            std::sync::atomic::Ordering::Release,
        );
        match result {
            Ok(()) => {
                status.set(
                    if library_failed
                        || matches!(badges.error, Some(err) if err != Failure::Network)
                    {
                        SyncStatus::Attention
                    } else if !library.is_empty()
                        || store.lock().unwrap().unlocks.values().any(|u| !u.synced)
                    {
                        SyncStatus::Syncing
                    } else if badges.error == Some(Failure::Network) {
                        SyncStatus::Offline
                    } else if badges.pending() {
                        SyncStatus::Syncing
                    } else {
                        SyncStatus::Ready
                    },
                );
                delay = 30;
                warned = false;
                next_attempt = Instant::now() + Duration::from_secs(1);
            }
            Err(error) => {
                if error == Failure::Network {
                    http.reset();
                }
                status.set(if error == Failure::Network {
                    SyncStatus::Offline
                } else {
                    SyncStatus::Attention
                });
                // Reauthenticate after errors. No rejected or malformed response consumes an award.
                verified = false;
                let quiet_offline = error == Failure::Network
                    && (active.as_ref().is_some_and(|g| g.ready)
                        || (active.is_none() && auth.is_some()));
                if !warned && !quiet_offline {
                    let generation = active.as_ref().map_or(0, |g| g.generation);
                    let title = match error {
                        Failure::Network if active.as_ref().is_some_and(|g| g.ready) => {
                            "Achievements offline - sync later"
                        }
                        Failure::Network => "Achievements need internet once",
                        Failure::Rejected => "Achievement sync needs attention",
                        Failure::Authentication => "Achievements: check account config",
                        Failure::Invalid => "Achievements: data or storage error",
                    };
                    let _ = notices.send(Notice::status(generation, title));
                    warned = true;
                }
                next_attempt = Instant::now() + Duration::from_secs(delay);
                delay = (delay * 2).min(300);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn empty_session_unlock_lists_may_be_omitted() {
        assert!(unlocked(&json!({"Success":true})).unwrap().is_empty());
        assert_eq!(
            unlocked(&json!({"Unlocks":[{"ID":7,"When":123}]})).unwrap(),
            [7].into()
        );
        assert!(unlocked(&json!({"Unlocks":"invalid"})).is_err());
    }
    struct Fake {
        reply: Value,
        fields: Vec<(String, String)>,
    }
    impl Transport for Fake {
        fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, Failure> {
            self.fields = fields
                .iter()
                .map(|(k, v)| (k.to_string(), v.clone()))
                .collect();
            Ok(self.reply.clone())
        }
    }
    #[test]
    fn delayed_awards_use_original_time_and_softcore_signature() {
        let mut http = Fake {
            reply: json!({"Success":true}),
            fields: vec![],
        };
        let auth = Auth {
            username: "Player".into(),
            token: "secret".into(),
        };
        let unlock = Unlock {
            id: 123,
            hash: "abcdef".into(),
            earned_at: 1000,
            synced: false,
        };
        award(&mut http, &auth, &unlock, 1060).unwrap();
        let fields: std::collections::BTreeMap<_, _> = http.fields.into_iter().collect();
        assert_eq!(fields["o"], "60");
        assert_eq!(fields["h"], "0");
        assert_eq!(
            fields["v"],
            format!("{:x}", md5::compute("123Player012360"))
        );
    }
    #[test]
    fn an_http_success_is_not_an_award_acknowledgment() {
        let auth = Auth {
            username: "Player".into(),
            token: "secret".into(),
        };
        let unlock = Unlock {
            id: 1,
            hash: "a".into(),
            earned_at: 100,
            synced: false,
        };
        for reply in [json!({"Success":false,"Error":"Expired token"}), json!({})] {
            let mut http = Fake {
                reply,
                fields: vec![],
            };
            assert_eq!(award(&mut http, &auth, &unlock, 50), Err(Failure::Rejected));
            assert!(!http.fields.iter().any(|(k, _)| k == "o"));
        }
    }
}

fn ping(
    http: &mut impl Transport,
    auth: &Auth,
    status: &Status,
    active: &Active,
    game: &Game,
) -> Result<(), Failure> {
    let presence = status
        .presence
        .lock()
        .unwrap()
        .as_ref()
        .filter(|(generation, text)| *generation == active.generation && !text.is_empty())
        .map(|(_, text)| text.clone())
        .unwrap_or_else(|| format!("Playing {}", game.title));
    call(
        http,
        auth,
        "ping",
        &[
            ("g", game.id.to_string()),
            ("h", "0".into()),
            ("x", active.hash.clone()),
            ("m", presence),
        ],
    )?;
    Ok(())
}

#[cfg(test)]
mod presence_tests {
    use super::*;
    #[test]
    fn heartbeat_uses_current_generation_and_separate_hash_field() {
        struct Capture(Vec<(String, String)>);
        impl Transport for Capture {
            fn call(&mut self, fields: &[(&str, String)]) -> Result<Value, Failure> {
                self.0 = fields
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.clone()))
                    .collect();
                Ok(serde_json::json!({"Success":true}))
            }
        }
        let mut http = Capture(vec![]);
        let auth = Auth {
            username: "test".into(),
            token: "fixture".into(),
        };
        let status = Status::default();
        let active = Active {
            generation: 2,
            hash: "rom-hash".into(),
            ready: true,
            online: true,
            last_ping: Instant::now(),
        };
        let game = Game {
            id: 1,
            console: 5,
            title: "Test".into(),
            presence: String::new(),
            achievements: vec![],
        };
        for (generation, text, expected) in [
            (1, "Old game", "Playing Test"),
            (2, "Level 3", "Level 3"),
            (2, "", "Playing Test"),
        ] {
            *status.presence.lock().unwrap() = Some((generation, text.into()));
            ping(&mut http, &auth, &status, &active, &game).unwrap();
            assert!(http.0.contains(&("m".into(), expected.into())));
            assert!(http.0.contains(&("x".into(), "rom-hash".into())));
        }
    }
}

fn unlocked_ids(server: &BTreeSet<u32>, store: &Mutex<Store>) -> BTreeSet<u32> {
    let mut skip = server.clone();
    skip.extend(store.lock().unwrap().unlocks.keys().copied());
    skip
}

// Metadata-only library sync spans 0..100%; when active-game badges are queued alongside
// metadata preparation, metadata and badge downloads share 50/50.
fn cache_progress(
    total: usize,
    remaining: usize,
    badges_pending: bool,
    badge_percent: u8,
) -> Option<u8> {
    if remaining > 0 {
        let span = if badges_pending { 50 } else { 100 };
        Some((total.saturating_sub(remaining) as u64 * span / total.max(1) as u64) as u8)
    } else if badges_pending {
        Some(if total > 0 {
            50 + badge_percent / 2
        } else {
            badge_percent
        })
    } else {
        None
    }
}

#[cfg(test)]
mod cache_progress_tests {
    use super::{cache_progress, classify_http_error, classify_transport_error, Failure, Http};
    use std::io::{Read, Write};
    use std::net::TcpListener;

    #[test]
    fn progress_covers_metadata_then_badges_and_hides_when_finished() {
        assert_eq!(cache_progress(10, 10, false, 100), Some(0));
        assert_eq!(cache_progress(10, 5, false, 100), Some(50));
        assert_eq!(cache_progress(10, 5, true, 20), Some(25));
        assert_eq!(cache_progress(10, 1, true, 10), Some(45));
        assert_eq!(cache_progress(10, 0, true, 20), Some(60));
        assert_eq!(cache_progress(10, 0, false, 100), None);
        assert_eq!(cache_progress(0, 0, true, 62), Some(62));
        assert_eq!(cache_progress(0, 0, false, 100), None);
    }

    #[test]
    fn transport_and_http_errors_distinguish_outages_from_missing_assets() {
        assert_eq!(
            classify_transport_error(ureq::Error::Io(std::io::Error::new(
                std::io::ErrorKind::ConnectionReset,
                "drop"
            ))),
            Failure::Network
        );
        assert_eq!(
            classify_transport_error(ureq::Error::BodyStalled),
            Failure::Network
        );
        assert_eq!(
            classify_transport_error(ureq::Error::ConnectionFailed),
            Failure::Network
        );
        assert_eq!(
            classify_transport_error(ureq::Error::HostNotFound),
            Failure::Network
        );
        assert_eq!(
            classify_transport_error(ureq::Error::LargeResponseHeader(1, 0)),
            Failure::Invalid
        );
        assert_eq!(
            classify_http_error(ureq::Error::StatusCode(404)),
            Failure::Invalid
        );
        assert_eq!(
            classify_http_error(ureq::Error::StatusCode(503)),
            Failure::Network
        );
    }

    #[test]
    fn interrupted_chunked_json_response_is_classified_as_network() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = [0u8; 512];
            let _ = stream.read(&mut req);
            // Send chunked headers + partial JSON chunk, then drop connection before 0-chunk.
            let _ = stream.write_all(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Type: application/json\r\n\r\n10\r\n{\"Success\":true,",
            );
            let _ = stream.flush();
        });
        let mut http = Http::new();
        let url = format!("http://{addr}/dorequest.php");
        let err = http.post_to(&url, &[("r", "patch".into())]).unwrap_err();
        server.join().unwrap();
        assert_eq!(err, Failure::Network);
    }
}
