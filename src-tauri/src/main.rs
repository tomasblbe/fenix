#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{menu::{Menu, MenuItem}, tray::TrayIconBuilder, Manager, PhysicalPosition, PhysicalSize};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // stretch the window along the bottom of the main screen
            let win = app.get_webview_window("main").unwrap();
            if let Some(m) = win.primary_monitor()? {
                let area = m.work_area();
                let h = (120.0 * m.scale_factor()) as u32;
                win.set_size(PhysicalSize::new(area.size.width, h))?;
                win.set_position(PhysicalPosition::new(
                    area.position.x,
                    area.position.y + area.size.height as i32 - h as i32,
                ))?;
            }
            win.show()?;

            let quit = MenuItem::with_id(app, "quit", "Vypnúť", true, None::<&str>)?;
            let toggle = MenuItem::with_id(app, "toggle", "Skryť / ukázať", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .on_menu_event(|app, e| match e.id.as_ref() {
                    "quit" => app.exit(0),
                    "toggle" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = if w.is_visible().unwrap_or(true) { w.hide() } else { w.show() };
                        }
                    }
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start");
}
