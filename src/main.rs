// Hide the console window in release builds (GUI app).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod binaries;
mod config;
mod consts;
mod convert;
mod douyin;
mod download;
mod emit;
mod history;
mod i18n;
mod sites;
mod toolcheck;
mod types;
mod update;
mod util;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let bin = binaries::Binaries::new();
    let config = config::Config::load(&bin.app_dir);
    // Without a remembered size the first frame fits the window to the monitor.
    let window = app::WindowState::load(&config);
    let size = window.as_ref().map_or([1220.0, 840.0], |w| [w.width, w.height]);
    let options = eframe::NativeOptions {
        centered: true,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size([820.0, 560.0])
            .with_maximized(window.is_some_and(|w| w.maximized))
            .with_title(format!("{} v{}", consts::APP_NAME, consts::VERSION)),
        ..Default::default()
    };
    eframe::run_native(
        &format!("{} v{}", consts::APP_NAME, consts::VERSION),
        options,
        Box::new(|cc| Ok(Box::new(app::App::new(cc, bin, config)))),
    )
}
