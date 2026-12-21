//! Pure parsers for system tool output. Kept free of I/O so they're tested on
//! any OS.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VolumeSettings {
    /// None when the current output device has no volume control (e.g. HDMI).
    pub output_volume: Option<f32>,
    pub input_volume: Option<f32>,
    pub output_muted: bool,
}

/// Parses AppleScript's `get volume settings`, e.g.
/// `output volume:50, input volume:75, alert volume:100, output muted:false`.
pub fn volume_settings(text: &str) -> Result<VolumeSettings, String> {
    let mut output_volume = None;
    let mut input_volume = None;
    let mut output_muted = None;

    for part in text.split(',') {
        let Some((key, value)) = part.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "output volume" => output_volume = value.parse::<f32>().ok(),
            "input volume" => input_volume = value.parse::<f32>().ok(),
            "output muted" => output_muted = Some(value == "true"),
            _ => {}
        }
    }

    let output_muted =
        output_muted.ok_or_else(|| format!("unexpected volume settings: {text:?}"))?;
    Ok(VolumeSettings {
        output_volume,
        input_volume,
        output_muted,
    })
}

/// Finds the Wi-Fi device (en0, en1...) in `networksetup -listallhardwareports`.
pub fn wifi_interface(text: &str) -> Option<String> {
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let port = line.trim().strip_prefix("Hardware Port:").map(str::trim);
        if matches!(port, Some("Wi-Fi") | Some("AirPort")) {
            return lines
                .next()
                .and_then(|l| l.trim().strip_prefix("Device:"))
                .map(|d| d.trim().to_string())
                .filter(|d| !d.is_empty());
        }
    }
    None
}

/// Parses `networksetup -getairportpower en0`:
/// `Wi-Fi Power (en0): On`.
pub fn airport_power(text: &str) -> Result<bool, String> {
    match text.rsplit(':').next().map(str::trim) {
        Some("On") => Ok(true),
        Some("Off") => Ok(false),
        _ => Err(format!("unexpected Wi-Fi power output: {text:?}")),
    }
}

/// Parses `blueutil -p` (`1` or `0`).
pub fn blueutil_power(text: &str) -> Result<bool, String> {
    match text.trim() {
        "1" => Ok(true),
        "0" => Ok(false),
        other => Err(format!("unexpected blueutil output: {other:?}")),
    }
}

/// Parses `system_profiler SPBluetoothDataType`. Newer macOS says
/// `State: On`, older says `Bluetooth Power: On`.
pub fn profiler_bluetooth_power(text: &str) -> Result<bool, String> {
    for line in text.lines() {
        let line = line.trim();
        for key in ["State:", "Bluetooth Power:"] {
            if let Some(v) = line.strip_prefix(key) {
                return Ok(v.trim().eq_ignore_ascii_case("on"));
            }
        }
    }
    Err("Bluetooth state not found in system_profiler output".into())
}

/// Reads Focus (Do Not Disturb) from `~/Library/DoNotDisturb/DB/Assertions.json`:
/// any active assertion record means a Focus is on.
pub fn focus_active(json: &str) -> Result<bool, String> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("bad Focus data: {e}"))?;
    let data = v
        .get("data")
        .and_then(|d| d.as_array())
        .ok_or("bad Focus data: no data array")?;
    Ok(data.iter().any(|entry| {
        entry
            .get("storeAssertionRecords")
            .and_then(|r| r.as_array())
            .is_some_and(|r| !r.is_empty())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_settings_normal() {
        let s = volume_settings(
            "output volume:50, input volume:75, alert volume:100, output muted:false",
        )
        .unwrap();
        assert_eq!(
            s,
            VolumeSettings {
                output_volume: Some(50.0),
                input_volume: Some(75.0),
                output_muted: false
            }
        );
    }

    #[test]
    fn volume_settings_missing_value_device() {
        let s = volume_settings(
            "output volume:missing value, input volume:missing value, alert volume:100, output muted:true",
        )
        .unwrap();
        assert_eq!(s.output_volume, None);
        assert_eq!(s.input_volume, None);
        assert!(s.output_muted);
    }

    #[test]
    fn volume_settings_garbage() {
        assert!(volume_settings("execution error").is_err());
    }

    #[test]
    fn wifi_interface_found_not_first() {
        let text = "\nHardware Port: Ethernet\nDevice: en0\nEthernet Address: aa\n\nHardware Port: Wi-Fi\nDevice: en1\nEthernet Address: bb\n";
        assert_eq!(wifi_interface(text).as_deref(), Some("en1"));
    }

    #[test]
    fn wifi_interface_absent() {
        assert_eq!(wifi_interface("Hardware Port: Thunderbolt Bridge\nDevice: bridge0\n"), None);
    }

    #[test]
    fn airport_power_values() {
        assert!(airport_power("Wi-Fi Power (en0): On").unwrap());
        assert!(!airport_power("Wi-Fi Power (en0): Off").unwrap());
        assert!(airport_power("en9 is not a Wi-Fi interface.").is_err());
    }

    #[test]
    fn blueutil_values() {
        assert!(blueutil_power("1\n").unwrap());
        assert!(!blueutil_power("0").unwrap());
        assert!(blueutil_power("").is_err());
    }

    #[test]
    fn profiler_new_and_old_formats() {
        assert!(profiler_bluetooth_power("Bluetooth Controller:\n      State: On\n").unwrap());
        assert!(!profiler_bluetooth_power("      State: Off").unwrap());
        assert!(profiler_bluetooth_power("  Bluetooth Power: On").unwrap());
        assert!(profiler_bluetooth_power("nothing here").is_err());
    }

    #[test]
    fn focus_on_and_off() {
        let on = r#"{"data":[{"storeAssertionRecords":[{"assertionDetails":{}}]}]}"#;
        let off = r#"{"data":[{"storeAssertionRecords":[]}]}"#;
        let off2 = r#"{"data":[{}]}"#;
        assert!(focus_active(on).unwrap());
        assert!(!focus_active(off).unwrap());
        assert!(!focus_active(off2).unwrap());
        assert!(focus_active("{}").is_err());
        assert!(focus_active("not json").is_err());
    }
}
