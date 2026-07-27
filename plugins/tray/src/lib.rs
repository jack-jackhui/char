mod commands;
mod ext;
mod menu_items;
mod schedule;
mod tray_icon;

pub use ext::*;
pub use menu_items::{HyprMenuItem, UpdateMenuState, handle_agenda_menu_event};

const PLUGIN_NAME: &str = "hypr-tray";

pub fn init() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    let specta_builder = make_specta_builder();

    tauri::plugin::Builder::<tauri::Wry>::new(PLUGIN_NAME)
        .invoke_handler(specta_builder.invoke_handler())
        .setup(|app, _api| {
            setup_update_listeners(app);
            Ok(())
        })
        .build()
}

fn setup_update_listeners(app: &tauri::AppHandle) {
    use ext::TrayPluginExt;
    use tauri::Listener;

    // Use raw Tauri listeners here instead of `tauri_specta::Event::listen`.
    // Plugin setup order can register tray listeners before updater2 has mounted
    // its Specta events, and Specta panics when an event is not in the registry.
    let handle = app.clone();
    app.listen("plugin:updater2:update-available-event", move |_event| {
        let _ = handle.tray().set_update_available(true);
    });

    let handle = app.clone();
    app.listen("plugin:updater2:update-downloading-event", move |_event| {
        let _ = menu_items::TrayCheckUpdate::set_state(&handle, UpdateMenuState::Downloading);
        let _ = handle.tray().set_update_available(true);
    });

    let handle = app.clone();
    app.listen("plugin:updater2:update-ready-event", move |event| {
        let version =
            serde_json::from_str::<tauri_plugin_updater2::UpdateReadyEvent>(event.payload())
                .map(|payload| payload.version)
                .unwrap_or_default();

        let _ = menu_items::TrayCheckUpdate::set_state(
            &handle,
            UpdateMenuState::RestartToApply(version),
        );
        let _ = handle.tray().set_update_available(true);
    });

    let handle = app.clone();
    app.listen(
        "plugin:updater2:update-download-failed-event",
        move |_event| {
            let _ =
                menu_items::TrayCheckUpdate::set_state(&handle, UpdateMenuState::CheckForUpdate);
            let _ = handle.tray().set_update_available(false);
        },
    );

    let handle = app.clone();
    app.listen("plugin:updater2:updated-event", move |_event| {
        let _ = menu_items::TrayCheckUpdate::set_state(&handle, UpdateMenuState::CheckForUpdate);
        let _ = handle.tray().set_update_available(false);
    });
}

fn make_specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .plugin_name(PLUGIN_NAME)
        .commands(tauri_specta::collect_commands![
            commands::set_tray_icon_visible,
            commands::set_tray_schedule,
        ])
        .error_handling(tauri_specta::ErrorHandlingMode::Result)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn export_types() {
        const OUTPUT_FILE: &str = "./js/bindings.gen.ts";

        make_specta_builder()
            .export(
                specta_typescript::Typescript::default()
                    .formatter(specta_typescript::formatter::prettier)
                    .bigint(specta_typescript::BigIntExportBehavior::Number),
                OUTPUT_FILE,
            )
            .unwrap();

        let content = std::fs::read_to_string(OUTPUT_FILE).unwrap();
        std::fs::write(OUTPUT_FILE, format!("// @ts-nocheck\n{content}")).unwrap();
    }
}
