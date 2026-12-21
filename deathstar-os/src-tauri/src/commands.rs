//! Tauri commands. All are `async`, so Tauri runs them off the main thread and
//! the window keeps painting while system tools run.

use crate::{macos, parse, run};
use serde::Serialize;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long a slow Bluetooth fallback reading is reused.
const BLUETOOTH_CACHE: Duration = Duration::from_secs(20);

#[derive(Default)]
pub struct AppState {
    /// Microphone level to restore when unmuting.
    mic_restore: Mutex<Option<f32>>,
    /// Wi-Fi device name (en0/en1...), looked up once.
    wifi_iface: Mutex<Option<String>>,
    /// Last system_profiler Bluetooth reading (only used without blueutil).
    bt_cache: Mutex<Option<(Instant, bool)>>,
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

#[derive(Debug, Serialize)]
pub struct Bluetooth {
    pub enabled: bool,
    /// False without blueutil: we can read Bluetooth but not switch it.
    pub can_toggle: bool,
}

#[derive(Debug, Serialize)]
pub struct Snapshot {
    pub audio: Probe<parse::VolumeSettings>,
    pub wifi: Probe<bool>,
    pub bluetooth: Probe<Bluetooth>,
    pub brightness: Probe<f32>,
    pub camera_in_use: Probe<bool>,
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
        camera_in_use: macos::camera_in_use().into(),
        focus: focus.into(),
    })
}

async fn read_audio() -> Result<parse::VolumeSettings, String> {
    parse::volume_settings(&run::osascript("get volume settings").await?)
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
    run::osascript(&format!("set volume output volume {v}")).await.map(drop)
}

#[tauri::command]
pub async fn set_output_muted(muted: bool) -> Result<(), String> {
    run::osascript(&format!("set volume output muted {muted}")).await.map(drop)
}

#[tauri::command]
pub async fn set_input_volume(volume: f32) -> Result<(), String> {
    let v = clamp_percent(volume)?;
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
    let iface = wifi_iface(state).await?;
    parse::airport_power(&run::run("/usr/sbin/networksetup", &["-getairportpower", &iface]).await?)
}

#[tauri::command]
pub async fn set_wifi(enabled: bool, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let iface = wifi_iface(&state).await?;
    let power = if enabled { "on" } else { "off" };
    run::run("/usr/sbin/networksetup", &["-setairportpower", &iface, power])
        .await
        .map(drop)
}

async fn read_bluetooth(state: &AppState) -> Result<Bluetooth, String> {
    if let Some(blueutil) = run::find_tool("blueutil") {
        let enabled = parse::blueutil_power(&run::run(&blueutil, &["-p"]).await?)?;
        return Ok(Bluetooth { enabled, can_toggle: true });
    }
    // Without blueutil, system_profiler can read it but is slow, so cache it.
    if let Some((at, enabled)) = *state.bt_cache.lock().unwrap() {
        if at.elapsed() < BLUETOOTH_CACHE {
            return Ok(Bluetooth { enabled, can_toggle: false });
        }
    }
    let text = run::run_with_timeout(
        "/usr/sbin/system_profiler",
        &["SPBluetoothDataType"],
        Duration::from_secs(8),
    )
    .await?;
    let enabled = parse::profiler_bluetooth_power(&text)?;
    *state.bt_cache.lock().unwrap() = Some((Instant::now(), enabled));
    Ok(Bluetooth { enabled, can_toggle: false })
}

#[tauri::command]
pub async fn set_bluetooth(enabled: bool) -> Result<(), String> {
    let blueutil = run::find_tool("blueutil")
        .ok_or("Switching Bluetooth needs blueutil: brew install blueutil")?;
    run::run(&blueutil, &["-p", if enabled { "1" } else { "0" }])
        .await
        .map(drop)
}

#[tauri::command]
pub async fn set_brightness(level: f32) -> Result<(), String> {
    macos::set_brightness(clamp_percent(level)?)
}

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
}
