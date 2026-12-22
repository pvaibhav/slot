use std::path::PathBuf;

use android_activity::AndroidApp;
use jni::objects::{JObject, JString};
use jni::JavaVM;
use slot_power::{Battery, BatteryReader, Charge, OnlineCheck, VolumeSetter};

const ALL_FILES: &str = "android.settings.MANAGE_APP_ALL_FILES_ACCESS_PERMISSION";

fn with_activity<T>(
    app: &AndroidApp,
    f: impl FnOnce(&mut jni::JNIEnv, &JObject) -> jni::errors::Result<T>,
) -> Option<T> {
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }.ok()?;
    let mut env = vm.attach_current_thread().ok()?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
    let out = f(&mut env, &activity);
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    out.map_err(|e| eprintln!("slot: jni: {e}")).ok()
}

pub fn granted(app: &AndroidApp) -> bool {
    with_activity(app, |env, _| {
        env.call_static_method(
            "android/os/Environment",
            "isExternalStorageManager",
            "()Z",
            &[],
        )?
        .z()
    })
    .unwrap_or(false)
}

pub fn request(app: &AndroidApp) {
    with_activity(app, |env, activity| {
        let package = env
            .call_method(activity, "getPackageName", "()Ljava/lang/String;", &[])?
            .l()?;
        let package: String = env.get_string(&JString::from(package))?.into();
        let action = env.new_string(ALL_FILES)?;
        let uri = env.new_string(format!("package:{package}"))?;
        let uri = env
            .call_static_method(
                "android/net/Uri",
                "parse",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[(&uri).into()],
            )?
            .l()?;
        let intent = env.new_object(
            "android/content/Intent",
            "(Ljava/lang/String;Landroid/net/Uri;)V",
            &[(&action).into(), (&uri).into()],
        )?;
        env.call_method(
            activity,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[(&intent).into()],
        )?;
        Ok(())
    });
}

pub fn native_lib_dir(app: &AndroidApp) -> Option<PathBuf> {
    with_activity(app, |env, activity| {
        let info = env
            .call_method(
                activity,
                "getApplicationInfo",
                "()Landroid/content/pm/ApplicationInfo;",
                &[],
            )?
            .l()?;
        let dir = env
            .get_field(&info, "nativeLibraryDir", "Ljava/lang/String;")?
            .l()?;
        let dir: String = env.get_string(&JString::from(dir))?.into();
        Ok(PathBuf::from(dir))
    })
}

const CAPACITY: i32 = 4;
const STATUS: i32 = 6;

fn read_battery(env: &mut jni::JNIEnv, activity: &JObject) -> jni::errors::Result<Battery> {
    let name = env.new_string("batterymanager")?;
    let manager = env
        .call_method(
            activity,
            "getSystemService",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            &[(&name).into()],
        )?
        .l()?;
    let mut property = |id: i32| -> jni::errors::Result<i32> {
        env.call_method(&manager, "getIntProperty", "(I)I", &[id.into()])?
            .i()
    };
    let percent = property(CAPACITY)?;
    let charge = match property(STATUS)? {
        2 => Charge::Charging,
        3 | 4 => Charge::Discharging,
        5 => Charge::Full,
        _ => Charge::Unknown,
    };
    Ok(Battery {
        percent: percent.clamp(0, 100) as u8,
        charge,
    })
}

pub fn battery_reader(app: &AndroidApp) -> Option<BatteryReader> {
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }.ok()?;
    let activity = {
        let env = vm.attach_current_thread().ok()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        env.new_global_ref(activity).ok()?
    };
    Some(Box::new(move || {
        let mut env = vm.attach_current_thread_permanently().ok()?;
        let read = env.with_local_frame(8, |env| read_battery(env, activity.as_obj()));
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        read.ok()
    }))
}

const STREAM_MUSIC: i32 = 3;

fn stream_levels<'local>(
    env: &mut jni::JNIEnv<'local>,
    activity: &JObject,
) -> jni::errors::Result<(JObject<'local>, i32, i32)> {
    let name = env.new_string("audio")?;
    let manager = env
        .call_method(
            activity,
            "getSystemService",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            &[(&name).into()],
        )?
        .l()?;
    let max = env
        .call_method(
            &manager,
            "getStreamMaxVolume",
            "(I)I",
            &[STREAM_MUSIC.into()],
        )?
        .i()?;
    let now = env
        .call_method(&manager, "getStreamVolume", "(I)I", &[STREAM_MUSIC.into()])?
        .i()?;
    Ok((manager, now, max))
}

pub fn system_volume(app: &AndroidApp) -> Option<u8> {
    with_activity(app, |env, activity| {
        env.with_local_frame(8, |env| {
            let (_, now, max) = stream_levels(env, activity)?;
            Ok(percent_of(now, max))
        })
    })
}

fn percent_of(index: i32, max: i32) -> u8 {
    match max {
        m if m <= 0 => 0,
        m => ((index.clamp(0, m) * 100 + m / 2) / m) as u8,
    }
}

fn index_of(percent: u8, max: i32) -> i32 {
    (i32::from(percent.min(100)) * max + 50) / 100
}

pub fn volume_setter(app: &AndroidApp) -> Option<VolumeSetter> {
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }.ok()?;
    let activity = {
        let env = vm.attach_current_thread().ok()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        env.new_global_ref(activity).ok()?
    };
    Some(Box::new(move |percent| {
        let Ok(mut env) = vm.attach_current_thread_permanently() else {
            return;
        };
        let set = env.with_local_frame(8, |env| {
            let (manager, _, max) = stream_levels(env, activity.as_obj())?;
            env.call_method(
                &manager,
                "setStreamVolume",
                "(III)V",
                &[STREAM_MUSIC.into(), index_of(percent, max).into(), 0.into()],
            )?;
            Ok::<_, jni::errors::Error>(())
        });
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        if let Err(e) = set {
            eprintln!("slot: volume: {e}");
        }
    }))
}

const NET_CAPABILITY_INTERNET: i32 = 12;

fn has_internet(env: &mut jni::JNIEnv, activity: &JObject) -> jni::errors::Result<bool> {
    let name = env.new_string("connectivity")?;
    let manager = env
        .call_method(
            activity,
            "getSystemService",
            "(Ljava/lang/String;)Ljava/lang/Object;",
            &[(&name).into()],
        )?
        .l()?;
    let network = env
        .call_method(&manager, "getActiveNetwork", "()Landroid/net/Network;", &[])?
        .l()?;
    if network.is_null() {
        return Ok(false);
    }
    let caps = env
        .call_method(
            &manager,
            "getNetworkCapabilities",
            "(Landroid/net/Network;)Landroid/net/NetworkCapabilities;",
            &[(&network).into()],
        )?
        .l()?;
    if caps.is_null() {
        return Ok(false);
    }
    env.call_method(
        &caps,
        "hasCapability",
        "(I)Z",
        &[NET_CAPABILITY_INTERNET.into()],
    )?
    .z()
}

pub fn online_check(app: &AndroidApp) -> Option<OnlineCheck> {
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }.ok()?;
    let activity = {
        let env = vm.attach_current_thread().ok()?;
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
        env.new_global_ref(activity).ok()?
    };
    Some(Box::new(move || {
        let Ok(mut env) = vm.attach_current_thread_permanently() else {
            return false;
        };
        let online = env.with_local_frame(8, |env| has_internet(env, activity.as_obj()));
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        online.unwrap_or(false)
    }))
}

const ACTION_MAIN: &str = "android.intent.action.MAIN";
const CATEGORY_LAUNCHER: &str = "android.intent.category.LAUNCHER";
const ACTION_SETTINGS: &str = "android.settings.SETTINGS";
const FLAG_ACTIVITY_NEW_TASK: i32 = 0x1000_0000;
const FLAG_ACTIVITY_RESET_TASK_IF_NEEDED: i32 = 0x0020_0000;

fn action_intent<'local>(
    env: &mut jni::JNIEnv<'local>,
    action: &str,
) -> jni::errors::Result<JObject<'local>> {
    let action = env.new_string(action)?;
    env.new_object(
        "android/content/Intent",
        "(Ljava/lang/String;)V",
        &[(&action).into()],
    )
}

fn launcher_intent<'local>(env: &mut jni::JNIEnv<'local>) -> jni::errors::Result<JObject<'local>> {
    let intent = action_intent(env, ACTION_MAIN)?;
    let category = env.new_string(CATEGORY_LAUNCHER)?;
    env.call_method(
        &intent,
        "addCategory",
        "(Ljava/lang/String;)Landroid/content/Intent;",
        &[(&category).into()],
    )?;
    Ok(intent)
}

fn string_of(env: &mut jni::JNIEnv, object: JObject) -> jni::errors::Result<String> {
    if object.is_null() {
        return Ok(String::new());
    }
    Ok(env.get_string(&JString::from(object))?.into())
}

fn string_field(
    env: &mut jni::JNIEnv,
    object: &JObject,
    name: &str,
) -> jni::errors::Result<String> {
    let value = env.get_field(object, name, "Ljava/lang/String;")?.l()?;
    string_of(env, value)
}

fn installed_apps(
    env: &mut jni::JNIEnv,
    activity: &JObject,
) -> jni::errors::Result<Vec<slot::apps::Launchable>> {
    let pm = env
        .call_method(
            activity,
            "getPackageManager",
            "()Landroid/content/pm/PackageManager;",
            &[],
        )?
        .l()?;
    let intent = launcher_intent(env)?;
    let list = env
        .call_method(
            &pm,
            "queryIntentActivities",
            "(Landroid/content/Intent;I)Ljava/util/List;",
            &[(&intent).into(), 0.into()],
        )?
        .l()?;
    let count = env.call_method(&list, "size", "()I", &[])?.i()?;
    let mut apps = Vec::with_capacity(count.max(0) as usize);
    for at in 0..count {
        let app = env.with_local_frame(8, |env| {
            let info = env
                .call_method(&list, "get", "(I)Ljava/lang/Object;", &[at.into()])?
                .l()?;
            let activity_info = env
                .get_field(&info, "activityInfo", "Landroid/content/pm/ActivityInfo;")?
                .l()?;
            let package = string_field(env, &activity_info, "packageName")?;
            let name = string_field(env, &activity_info, "name")?;
            let label = env
                .call_method(
                    &info,
                    "loadLabel",
                    "(Landroid/content/pm/PackageManager;)Ljava/lang/CharSequence;",
                    &[(&pm).into()],
                )?
                .l()?;
            let label = match label.is_null() {
                true => JObject::null(),
                false => env
                    .call_method(&label, "toString", "()Ljava/lang/String;", &[])?
                    .l()?,
            };
            let label = string_of(env, label)?;
            Ok::<_, jni::errors::Error>(slot::apps::Launchable {
                label: match label.trim().is_empty() {
                    true => package.clone(),
                    false => label.trim().to_string(),
                },
                package,
                activity: name,
            })
        })?;
        apps.push(app);
    }
    Ok(apps)
}

fn start(
    env: &mut jni::JNIEnv,
    activity: &JObject,
    target: &slot::apps::Target,
) -> jni::errors::Result<()> {
    let intent = match target {
        slot::apps::Target::Settings => action_intent(env, ACTION_SETTINGS)?,
        slot::apps::Target::App(app) => {
            let intent = launcher_intent(env)?;
            let package = env.new_string(&app.package)?;
            let class = env.new_string(&app.activity)?;
            env.call_method(
                &intent,
                "setClassName",
                "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
                &[(&package).into(), (&class).into()],
            )?;
            intent
        }
    };
    env.call_method(
        &intent,
        "addFlags",
        "(I)Landroid/content/Intent;",
        &[(FLAG_ACTIVITY_NEW_TASK | FLAG_ACTIVITY_RESET_TASK_IF_NEEDED).into()],
    )?;
    env.call_method(
        activity,
        "startActivity",
        "(Landroid/content/Intent;)V",
        &[(&intent).into()],
    )?;
    Ok(())
}

pub struct AndroidLauncher {
    vm: JavaVM,
    activity: jni::objects::GlobalRef,
    own: String,
}

impl AndroidLauncher {
    pub fn new(app: &AndroidApp) -> Option<AndroidLauncher> {
        let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) }.ok()?;
        let (activity, own) = {
            let mut env = vm.attach_current_thread().ok()?;
            let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };
            let own = env
                .call_method(&activity, "getPackageName", "()Ljava/lang/String;", &[])
                .and_then(|v| v.l())
                .and_then(|p| string_of(&mut env, p))
                .ok()?;
            (env.new_global_ref(activity).ok()?, own)
        };
        Some(AndroidLauncher { vm, activity, own })
    }

    fn with_env<T>(
        &self,
        f: impl FnOnce(&mut jni::JNIEnv, &JObject) -> jni::errors::Result<T>,
    ) -> Option<T> {
        let mut env = self.vm.attach_current_thread_permanently().ok()?;
        let out = env.with_local_frame(16, |env| f(env, self.activity.as_obj()));
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
        }
        out.map_err(|e| eprintln!("slot: jni: {e}")).ok()
    }
}

impl slot::apps::Launcher for AndroidLauncher {
    fn own_package(&self) -> String {
        self.own.clone()
    }

    fn installed(&self) -> Vec<slot::apps::Launchable> {
        self.with_env(installed_apps).unwrap_or_default()
    }

    fn launch(&self, target: &slot::apps::Target) {
        self.with_env(|env, activity| start(env, activity, target));
    }
}
