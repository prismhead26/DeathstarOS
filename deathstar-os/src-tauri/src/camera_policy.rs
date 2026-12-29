//! Turning the camera off for every app, using Apple's own restriction:
//! a configuration profile with `com.apple.applicationaccess` → `allowCamera = false`.
//! macOS makes the person approve the profile in System Settings (no app can
//! install one silently), and removing it needs an admin password.

use serde::Serialize;
use std::path::{Path, PathBuf};

pub const PROFILE_ID: &str = "com.prismhead26.deathstaros.camera-off";
const PAYLOAD_ID: &str = "com.prismhead26.deathstaros.camera-off.restrictions";
// Fixed UUIDs, so installing again replaces the profile instead of adding another.
const PROFILE_UUID: &str = "6F1D2E7C-3B5A-4C2E-9D41-0E8A7B6C5D01";
const PAYLOAD_UUID: &str = "6F1D2E7C-3B5A-4C2E-9D41-0E8A7B6C5D02";

/// Where macOS puts the settings of installed profiles (readable by everyone).
pub const MANAGED_PREFS: &str = "/Library/Managed Preferences/com.apple.applicationaccess.plist";

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraPolicy {
    /// Camera allowed (no restriction installed).
    Allowed,
    /// Blocked for every app by the restriction.
    Blocked,
}

/// The `.mobileconfig` that blocks the camera.
pub fn profile_xml() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>PayloadContent</key>
  <array>
    <dict>
      <key>PayloadType</key><string>com.apple.applicationaccess</string>
      <key>PayloadIdentifier</key><string>{PAYLOAD_ID}</string>
      <key>PayloadUUID</key><string>{PAYLOAD_UUID}</string>
      <key>PayloadVersion</key><integer>1</integer>
      <key>PayloadDisplayName</key><string>Camera off</string>
      <key>allowCamera</key><false/>
    </dict>
  </array>
  <key>PayloadType</key><string>Configuration</string>
  <key>PayloadIdentifier</key><string>{PROFILE_ID}</string>
  <key>PayloadUUID</key><string>{PROFILE_UUID}</string>
  <key>PayloadVersion</key><integer>1</integer>
  <key>PayloadScope</key><string>System</string>
  <key>PayloadDisplayName</key><string>DeathstarOS: Camera Off</string>
  <key>PayloadDescription</key><string>Blocks every app from using any camera. Remove this profile (or use DeathstarOS) to turn the camera back on.</string>
  <key>PayloadOrganization</key><string>DeathstarOS</string>
  <key>PayloadRemovalDisallowed</key><false/>
</dict>
</plist>
"#
    )
}

/// Reads the effective camera restriction from managed-preferences plist bytes
/// (XML or binary). No file, or no `allowCamera` key, means allowed.
pub fn policy_from_plist(bytes: &[u8]) -> Result<CameraPolicy, String> {
    let value = plist::Value::from_reader(std::io::Cursor::new(bytes))
        .map_err(|e| format!("couldn't read camera restriction: {e}"))?;
    let allowed = value
        .as_dictionary()
        .and_then(|d| d.get("allowCamera"))
        .and_then(|v| v.as_boolean())
        .unwrap_or(true);
    Ok(if allowed { CameraPolicy::Allowed } else { CameraPolicy::Blocked })
}

pub fn read_policy(path: &Path) -> Result<CameraPolicy, String> {
    match std::fs::read(path) {
        Ok(bytes) => policy_from_plist(&bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(CameraPolicy::Allowed),
        Err(e) => Err(format!("couldn't read camera restriction: {e}")),
    }
}

/// Where the app keeps the profile file it hands to macOS.
pub fn profile_path() -> Result<PathBuf, String> {
    let home = std::env::var("HOME").map_err(|_| "HOME isn't set")?;
    Ok(PathBuf::from(home)
        .join("Library/Application Support/com.prismhead26.deathstaros")
        .join("DeathstarOS-Camera-Off.mobileconfig"))
}

/// macOS camera services. launchd restarts them at once, and coming back they
/// announce the camera as newly connected, so apps that were already running
/// (browsers in a Meet call, Zoom, FaceTime) find it again without a relaunch.
/// Names differ by Mac and macOS version; missing ones are ignored.
pub const CAMERA_SERVICES: &[&str] = &[
    "VDCAssistant",
    "AppleCameraAssistant",
    "appleh13camerad",
    "appleh16camerad",
    "cameracaptured",
];

/// Shell command run as admin: remove the profile and, only if that worked,
/// restart the camera services.
pub fn remove_command() -> String {
    format!(
        "/usr/bin/profiles remove -identifier {PROFILE_ID} && {{ /usr/bin/killall {} 2>/dev/null; true; }}",
        CAMERA_SERVICES.join(" ")
    )
}

/// AppleScript that runs `remove_command` behind the standard macOS admin
/// password prompt (one prompt). Fixed text: nothing from the UI goes into it.
pub fn remove_script() -> String {
    format!("do shell script \"{}\" with administrator privileges", remove_command())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_is_valid_plist_that_blocks_the_camera() {
        let xml = profile_xml();
        let v = plist::Value::from_reader_xml(xml.as_bytes()).expect("valid plist");
        let d = v.as_dictionary().unwrap();
        assert_eq!(d["PayloadIdentifier"].as_string(), Some(PROFILE_ID));
        assert_eq!(d["PayloadScope"].as_string(), Some("System"));
        let payload = d["PayloadContent"].as_array().unwrap()[0].as_dictionary().unwrap();
        assert_eq!(payload["PayloadType"].as_string(), Some("com.apple.applicationaccess"));
        assert_eq!(payload["allowCamera"].as_boolean(), Some(false));
    }

    #[test]
    fn policy_from_xml_and_binary() {
        let mut dict = plist::Dictionary::new();
        dict.insert("allowCamera".into(), false.into());
        let mut bin = Vec::new();
        plist::Value::Dictionary(dict.clone()).to_writer_binary(&mut bin).unwrap();
        assert_eq!(policy_from_plist(&bin).unwrap(), CameraPolicy::Blocked);

        let mut xml = Vec::new();
        dict.insert("allowCamera".into(), true.into());
        plist::Value::Dictionary(dict).to_writer_xml(&mut xml).unwrap();
        assert_eq!(policy_from_plist(&xml).unwrap(), CameraPolicy::Allowed);
    }

    #[test]
    fn missing_key_or_file_means_allowed() {
        let mut xml = Vec::new();
        plist::Value::Dictionary(plist::Dictionary::new()).to_writer_xml(&mut xml).unwrap();
        assert_eq!(policy_from_plist(&xml).unwrap(), CameraPolicy::Allowed);
        assert_eq!(
            read_policy(Path::new("/definitely/not/here.plist")).unwrap(),
            CameraPolicy::Allowed
        );
        assert!(policy_from_plist(b"garbage").is_err());
    }

    #[test]
    fn remove_script_uses_the_fixed_identifier() {
        let s = remove_script();
        assert!(s.contains("/usr/bin/profiles remove -identifier com.prismhead26.deathstaros.camera-off"));
        assert!(s.ends_with("with administrator privileges"));
        // No quote inside the command may break out of the AppleScript string.
        assert!(!remove_command().contains('"'));
    }

    #[test]
    fn camera_services_restart_only_after_a_successful_removal() {
        let cmd = remove_command();
        let (remove, restart) = cmd.split_once(" && ").expect("removal gates the restart");
        assert!(remove.starts_with("/usr/bin/profiles remove"));
        assert!(restart.contains("/usr/bin/killall VDCAssistant"));
        assert!(restart.contains("appleh13camerad"));
        // A service that doesn't exist on this Mac must not fail the whole action.
        assert!(restart.trim_end().ends_with("true; }"));
    }

    #[test]
    fn removal_and_restart_really_run_in_order() {
        // Same shape, with stand-in programs, run through a real shell.
        let out = std::process::Command::new("sh")
            .arg("-c")
            .arg("echo removed && { echo restarted; false 2>/dev/null; true; }")
            .output()
            .unwrap();
        assert!(out.status.success());
        assert_eq!(String::from_utf8_lossy(&out.stdout), "removed\nrestarted\n");
        let failed = std::process::Command::new("sh")
            .arg("-c")
            .arg("false && { echo restarted; true; }")
            .output()
            .unwrap();
        assert!(!failed.status.success(), "a failed removal is reported");
        assert!(failed.stdout.is_empty(), "and nothing is restarted");
    }
}
