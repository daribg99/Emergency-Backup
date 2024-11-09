mod backup;
mod gui;
mod input;

use eframe::egui;
use egui::viewport::ViewportBuilder;
use std::sync::Arc;
use image::open;

fn main() {

    let img = open("src/images/backup_icon.png").expect("Unable to load image");
    let icon_data = img.to_rgba8().into_raw();

    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Backup Tool")
            .with_maximized(true)
            .with_icon(Arc::new(egui::IconData {
                rgba: icon_data,
                width: img.width() as u32,
                height: img.height() as u32,
            })),
        ..Default::default()
    };
    
    eframe::run_native(
        "Backup Tool",
        options,
        Box::new(|_cc| Ok(Box::new(gui::MyApp::new()))),
    ).expect("Error starting the application");
}

