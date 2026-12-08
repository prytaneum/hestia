/// Opens the webview inspector, which is where a plugin's frame and worker can be debugged.
/// Tauri compiles it into debug builds and into release builds with the `inspector` feature.
#[tauri::command]
pub fn open_inspector(window: tauri::WebviewWindow) -> Result<(), String> {
    #[cfg(any(debug_assertions, feature = "inspector"))]
    {
        window.open_devtools();
        Ok(())
    }
    #[cfg(not(any(debug_assertions, feature = "inspector")))]
    {
        let _ = window;
        Err(
            "this build has no inspector; build the desktop with the `inspector` feature"
                .to_owned(),
        )
    }
}
