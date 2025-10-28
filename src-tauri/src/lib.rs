#[cfg(feature = "a")]
#[path = "lib/feature_a.rs"]
mod feature;

#[cfg(feature = "b")]
#[path = "lib/feature_b.rs"]
mod feature;

use feature::greet_impl;

#[tauri::command]
fn greet(name: &str) -> String {
    greet_impl(name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
