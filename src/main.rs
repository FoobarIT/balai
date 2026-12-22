// Pas de console derrière la fenêtre dans la version finale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(windows))]
compile_error!("Balai fonctionne uniquement sous Windows.");

mod app;
mod engine;
mod lang;
mod rtl;
mod ui;
mod views;

use eframe::egui;

fn main() -> eframe::Result {
    engine::winapi::use_system_libraries();
    // Le parcours des dossiers est récursif : large pile pour les arborescences profondes.
    rayon::ThreadPoolBuilder::new()
        .stack_size(16 << 20)
        .build_global()
        .expect("création des threads de travail");

    engine::util::leave_folder();

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("icône intégrée au programme");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([860.0, 540.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Balai",
        options,
        Box::new(|cc| {
            let mut app = app::App::new(&cc.egui_ctx, cc.storage);
            app.check_drives(&cc.egui_ctx);
            app.check_updates(&cc.egui_ctx);
            app.repair_moves(&cc.egui_ctx);
            // Relancé en administrateur pour reprendre une désinstallation ou une recherche.
            let mut options = std::env::args().skip(1);
            if let (Some(option), Some(value)) = (options.next(), options.next()) {
                match option.as_str() {
                    engine::winapi::UNINSTALL_OPTION => app.resume_uninstall(&cc.egui_ctx, value),
                    engine::winapi::UNBLOCK_OPTION => app.unblock(&cc.egui_ctx, vec![value.into()]),
                    engine::winapi::OPEN_OPTION => app.open_named(&cc.egui_ctx, &value),
                    engine::winapi::SCAN_OPTION => {
                        let root = options.next().unwrap_or_default();
                        app.resume_scan(&cc.egui_ctx, root.into(), &value);
                    }
                    _ => {}
                }
            }
            Ok(Box::new(app))
        }),
    )
}
