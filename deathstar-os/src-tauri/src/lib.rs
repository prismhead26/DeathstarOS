mod camera_policy;
mod commands;
mod macos;
mod parse;
mod run;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(commands::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::set_output_volume,
            commands::set_output_muted,
            commands::set_input_volume,
            commands::set_input_muted,
            commands::set_wifi,
            commands::set_bluetooth,
            commands::set_brightness,
            commands::set_camera_blocked,
            commands::open_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DeathstarOS");
}
