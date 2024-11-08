mod backup;
mod gui;
mod input;

fn main() {
    let options = eframe::NativeOptions::default();
    
    eframe::run_native(
        "Backup Tool",
        options,
        Box::new(|_cc| Ok(Box::new(gui::MyApp::new()))),
    ).expect("Error starting the application");
}

