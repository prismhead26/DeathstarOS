//! Tauri commands. All are `async`, so Tauri runs them off the main thread and
//! the window keeps painting while system tools run.
//!
//! Cost per refresh: sound, brightness, camera and Focus are native calls or a
//! file read (no process). Wi-Fi and Bluetooth need a tool, so their readings
//! are cached for a few seconds and dropped as soon as the app changes them.

use crate::camera_policy::{self, CameraPolicy};
use crate::{macos, parse, run};
use serde::Serialize;
use std::future::Future;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const WIFI_TTL: Duration = Duration::from_secs(10);
const BLUETOOTH_TTL: Duration = Duration::from_secs(10);
/// system_profiler is slow, so without blueutil Bluetooth is read less often.
const BLUETOOTH_PROFILER_TTL: Duration = Duration::from_secs(30);
/// macOS drops a downloaded profile that isn't installed after a few minutes.
const CAMERA_PENDING_FOR: Duration = Duration::from_secs(10 * 60);
/// Long enough for a person to type their password at the admin prompt.
const ADMIN_PROMPT_TIMEOUT: Duration = Duration::from_secs(180);

type Slot<T> = Mutex<Option<(Instant, T)>>;

#[derive(Default)]
pub struct AppState {
    /// Microphone level to restore when unmuting.
    mic_restore: Mutex<Option<f32>>,
    /// Wi-Fi device name (en0/en1...), looked up once.
    wifi_iface: Mutex<Option<String>>,
    wifi: Slot<bool>,
    bluetooth: Slot<Bluetooth>,
    /// When the camera-off profile was handed to macOS for approval.
    camera_requested: Mutex<Option<Instant>>,
}

/// Returns the cached value if it's younger than `ttl`, otherwise reads it
/// fresh. Failed reads aren't cached.
async fn cached<T, F>(slot: &Slot<T>, ttl: impl Fn(&T) -> Duration, read: F) -> Result<T, String>
where
    T: Clone,
    F: Future<Output = Result<T, String>>,
{
    if let Some((at, v)) = slot.lock().unwrap().as_ref() {
        if at.elapsed() < ttl(v) {
            return Ok(v.clone());
        }
    }
    let v = read.await?;
    *slot.lock().unwrap() = Some((Instant::now(), v.clone()));
    Ok(v)
}

fn forget<T>(slot: &Slot<T>) {
    *slot.lock().unwrap() = None;
}

/// One reading that either worked or didn't, so one broken control never
/// blanks the others.
#[derive(Debug, Serialize)]
pub struct Probe<T> {
    pub value: Option<T>,
    pub error: Option<String>,
}

impl<T> From<Result<T, String>> for Probe<T> {
    fn from(r: Result<T, String>) -> Self {
        match r {
            Ok(v) => Probe { value: Some(v), error: None },
            Err(e) => Probe { value: None, error: Some(e) },
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Bluetooth {
    pub enabled: bool,
    /// False without blueutil: we can read Bluetooth but not switch it.
    pub can_toggle: bool,
}

#[derive(Debug, Serialize)]
pub struct Camera {
    /// Some app is using a camera right now.
    pub in_use: bool,
    pub policy: CameraPolicy,
    /// The camera-off profile is waiting for approval in System Settings.
    pub pending: bool,
}

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub audio: Probe<parse::VolumeSettings>,
    pub wifi: Probe<bool>,
    pub bluetooth: Probe<Bluetooth>,
    pub brightness: Probe<f32>,
    pub camera: Probe<Camera>,
    pub focus: Probe<bool>,
}

/// Reads everything at once, in parallel. The UI makes one call per refresh.
#[tauri::command]
pub async fn get_snapshot(state: tauri::State<'_, AppState>) -> Result<Snapshot, String> {
    let (audio, wifi, bluetooth, focus) = tokio::join!(
        read_audio(),
        read_wifi(&state),
        read_bluetooth(&state),
        read_focus(),
    );
    Ok(Snapshot {
        audio: audio.into(),
        wifi: wifi.into(),
        bluetooth: bluetooth.into(),
        brightness: macos::brightness().into(),
        camera: read_camera(&state).into(),
        focus: focus.into(),
    })
}

// ---- Sound ----

/// Native CoreAudio first (no process); AppleScript if that ever fails.
async fn read_audio() -> Result<parse::VolumeSettings, String> {
    match macos::audio() {
        Ok(v) => Ok(v),
        Err(_) => parse::volume_settings(&run::osascript("get volume settings").await?),
    }
}

fn clamp_percent(v: f32) -> Result<f32, String> {
    if v.is_finite() {
        Ok(v.clamp(0.0, 100.0).round())
    } else {
        Err("level must be a number".into())
    }
}

#[tauri::command]
pub async fn set_output_volume(volume: f32) -> Result<(), String> {
    let v = clamp_percent(volume)?;
    if macos::set_output_volume(v).is_ok() {
        return Ok(());
    }
    run::osascript(&format!("set volume output volume {v}")).await.map(drop)
}

#[tauri::command]
pub async fn set_output_muted(muted: bool) -> Result<(), String> {
    if macos::set_output_muted(muted).is_ok() {
        return Ok(());
    }
    run::osascript(&format!("set volume output muted {muted}")).await.map(drop)
}

#[tauri::command]
pub async fn set_input_volume(volume: f32) -> Result<(), String> {
    let v = clamp_percent(volume)?;
    if macos::set_input_volume(v).is_ok() {
        return Ok(());
    }
    run::osascript(&format!("set volume input volume {v}")).await.map(drop)
}

/// macOS has no real mic mute, so mute = input level 0, and unmute puts the
/// previous level back.
#[tauri::command]
pub async fn set_input_muted(
    muted: bool,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    if muted {
        if let Ok(s) = read_audio().await {
            if let Some(v) = s.input_volume.filter(|v| *v > 0.0) {
                *state.mic_restore.lock().unwrap() = Some(v);
            }
        }
        set_input_volume(0.0).await
    } else {
        let restore = state.mic_restore.lock().unwrap().take().unwrap_or(50.0);
        set_input_volume(restore).await
    }
}

// ---- Wi-Fi and Bluetooth ----

async fn wifi_iface(state: &AppState) -> Result<String, String> {
    if let Some(i) = state.wifi_iface.lock().unwrap().clone() {
        return Ok(i);
    }
    let ports = run::run("/usr/sbin/networksetup", &["-listallhardwareports"]).await?;
    let iface = parse::wifi_interface(&ports).ok_or("no Wi-Fi hardware found")?;
    *state.wifi_iface.lock().unwrap() = Some(iface.clone());
    Ok(iface)
}

async fn read_wifi(state: &AppState) -> Result<bool, String> {
    cached(&state.wifi, |_| WIFI_TTL, async {
        let iface = wifi_iface(state).await?;
        parse::airport_power(
            &run::run("/usr/sbin/networksetup", &["-getairportpower", &iface]).await?,
        )
    })
    .await
}

#[tauri::command]
pub async fn set_wifi(enabled: bool, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let iface = wifi_iface(&state).await?;
    let power = if enabled { "on" } else { "off" };
    let r = run::run("/usr/sbin/networksetup", &["-setairportpower", &iface, power]).await;
    forget(&state.wifi);
    r.map(drop)
}

async fn read_bluetooth(state: &AppState) -> Result<Bluetooth, String> {
    let ttl = |b: &Bluetooth| if b.can_toggle { BLUETOOTH_TTL } else { BLUETOOTH_PROFILER_TTL };
    cached(&state.bluetooth, ttl, async {
        if let Some(blueutil) = run::find_tool("blueutil") {
            let enabled = parse::blueutil_power(&run::run(&blueutil, &["-p"]).await?)?;
            return Ok(Bluetooth { enabled, can_toggle: true });
        }
        let text = run::run_with_timeout(
            "/usr/sbin/system_profiler",
            &["SPBluetoothDataType"],
            Duration::from_secs(8),
        )
        .await?;
        let enabled = parse::profiler_bluetooth_power(&text)?;
        Ok(Bluetooth { enabled, can_toggle: false })
    })
    .await
}

#[tauri::command]
pub async fn set_bluetooth(enabled: bool, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let blueutil = run::find_tool("blueutil")
        .ok_or("Switching Bluetooth needs blueutil: brew install blueutil")?;
    let r = run::run(&blueutil, &["-p", if enabled { "1" } else { "0" }]).await;
    forget(&state.bluetooth);
    r.map(drop)
}

// ---- Display ----

#[tauri::command]
pub async fn set_brightness(level: f32) -> Result<(), String> {
    macos::set_brightness(clamp_percent(level)?)
}

// ---- Camera ----

fn read_camera(state: &AppState) -> Result<Camera, String> {
    let policy = camera_policy::read_policy(Path::new(camera_policy::MANAGED_PREFS))?;
    let mut requested = state.camera_requested.lock().unwrap();
    if policy == CameraPolicy::Blocked
        || requested.is_some_and(|at| at.elapsed() > CAMERA_PENDING_FOR)
    {
        *requested = None;
    }
    // Still read when blocked: the restriction only stops new camera sessions,
    // so an app that already had it open keeps it until it quits.
    let in_use = macos::camera_in_use()?;
    Ok(Camera { in_use, policy, pending: requested.is_some() })
}

/// Blocks or allows the camera for every app.
///
/// Block: writes the camera-off profile and hands it to macOS, which asks the
/// person to approve it in System Settings. Allow: removes the profile behind
/// the standard admin password prompt.
#[tauri::command]
pub async fn set_camera_blocked(
    blocked: bool,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    if blocked {
        let path = camera_policy::profile_path()?;
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir)
                .await
                .map_err(|e| format!("couldn't save the camera profile: {e}"))?;
        }
        tokio::fs::write(&path, camera_policy::profile_xml())
            .await
            .map_err(|e| format!("couldn't save the camera profile: {e}"))?;
        let path = path.to_str().ok_or("profile path isn't valid text")?;
        run::run("/usr/bin/open", &[path]).await?;
        *state.camera_requested.lock().unwrap() = Some(Instant::now());
        // Bring up the page where the person approves it.
        let _ = open_settings("profiles".into()).await;
        Ok(())
    } else {
        *state.camera_requested.lock().unwrap() = None;
        let policy = camera_policy::read_policy(Path::new(camera_policy::MANAGED_PREFS))?;
        if policy == CameraPolicy::Allowed {
            return Ok(()); // nothing installed (a pending request was just cancelled)
        }
        run::run_with_timeout(
            "/usr/bin/osascript",
            &["-e", &camera_policy::remove_script()],
            ADMIN_PROMPT_TIMEOUT,
        )
        .await
        .map(drop)
        .map_err(|e| {
            if e.contains("-128") || e.contains("canceled") || e.contains("cancelled") {
                "Cancelled: the camera is still off.".to_string()
            } else {
                e
            }
        })
    }
}

// ---- Focus ----

async fn read_focus() -> Result<bool, String> {
    let home = std::env::var("HOME").map_err(|_| "HOME isn't set")?;
    let path = format!("{home}/Library/DoNotDisturb/DB/Assertions.json");
    match tokio::fs::read_to_string(&path).await {
        Ok(json) => parse::focus_active(&json),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            Err("Reading Focus needs Full Disk Access".into())
        }
        Err(e) => Err(format!("couldn't read Focus state: {e}")),
    }
}

// ---- Settings ----

/// System Settings panes the UI may open. A fixed list, so the frontend can't
/// open arbitrary URLs.
fn settings_url(pane: &str) -> Option<&'static str> {
    Some(match pane {
        "camera" => "x-apple.systempreferences:com.apple.preference.security?Privacy_Camera",
        "microphone" => "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone",
        "full-disk-access" => "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles",
        "focus" => "x-apple.systempreferences:com.apple.Focus-Settings.extension",
        "sound" => "x-apple.systempreferences:com.apple.Sound-Settings.extension",
        "displays" => "x-apple.systempreferences:com.apple.Displays-Settings.extension",
        "bluetooth" => "x-apple.systempreferences:com.apple.BluetoothSettings",
        "wifi" => "x-apple.systempreferences:com.apple.wifi-settings-extension",
        "profiles" => "x-apple.systempreferences:com.apple.Profiles-Settings.extension",
        _ => return None,
    })
}

#[tauri::command]
pub async fn open_settings(pane: String) -> Result<(), String> {
    let url = settings_url(&pane).ok_or_else(|| format!("unknown settings pane: {pane}"))?;
    run::run("/usr/bin/open", &[url]).await.map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn clamp_percent_bounds() {
        assert_eq!(clamp_percent(-5.0).unwrap(), 0.0);
        assert_eq!(clamp_percent(150.0).unwrap(), 100.0);
        assert_eq!(clamp_percent(42.4).unwrap(), 42.0);
        assert!(clamp_percent(f32::NAN).is_err());
    }

    #[test]
    fn settings_panes_are_whitelisted() {
        assert!(settings_url("camera").is_some());
        assert!(settings_url("profiles").is_some());
        assert!(settings_url("https://example.com").is_none());
        assert!(settings_url("").is_none());
    }

    #[test]
    fn probe_from_result() {
        let ok: Probe<i32> = Ok(1).into();
        assert_eq!((ok.value, ok.error), (Some(1), None));
        let err: Probe<i32> = Err("x".to_string()).into();
        assert_eq!((err.value, err.error.as_deref()), (None, Some("x")));
    }

    #[tokio::test]
    async fn cache_reuses_then_expires_and_skips_errors() {
        let slot: Slot<u32> = Mutex::new(None);
        let calls = AtomicU32::new(0);
        let read = || async {
            Ok::<u32, String>(calls.fetch_add(1, Ordering::SeqCst) + 1)
        };

        assert_eq!(cached(&slot, |_| Duration::from_secs(60), read()).await.unwrap(), 1);
        assert_eq!(cached(&slot, |_| Duration::from_secs(60), read()).await.unwrap(), 1);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        // Expired: read again.
        assert_eq!(cached(&slot, |_| Duration::ZERO, read()).await.unwrap(), 2);

        // forget() drops it.
        forget(&slot);
        assert_eq!(cached(&slot, |_| Duration::from_secs(60), read()).await.unwrap(), 3);

        // Errors aren't cached: the old value stays.
        let failing = async { Err::<u32, String>("nope".into()) };
        assert!(cached(&slot, |_| Duration::ZERO, failing).await.is_err());
        assert_eq!(slot.lock().unwrap().as_ref().unwrap().1, 3);
    }
}
