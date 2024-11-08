use crate::backup::{get_connected_device, perform_backup};
use crate::input::{is_circle_drawn, is_horizontal_line_drawn};
use eframe::egui;
use rodio::{Decoder, OutputStream, Sink};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use std::process;

// Struct per la configurazione persistente
#[derive(Serialize, Deserialize, Default, Clone)]
struct AppConfig {
    source_dir: String,
    file_extension: String,
}

impl AppConfig {
    fn load() -> Self {
        if Path::new("config.json").exists() {
            let file = File::open("config.json").expect("Impossibile aprire il file di configurazione");
            serde_json::from_reader(file).expect("Errore di parsing del file di configurazione")
        } else {
            Self::default()
        }
    }

    fn save(&self) {
        let file = File::create("config.json").expect("Impossibile creare il file di configurazione");
        serde_json::to_writer_pretty(file, self).expect("Errore durante il salvataggio della configurazione");
    }
}

// Funzione per riprodurre un suono
fn play_sound(file_path: &str) {
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let sink = Sink::try_new(&stream_handle).unwrap();

    let file = BufReader::new(File::open(file_path).unwrap());
    let source = Decoder::new(file).unwrap();
    sink.append(source);

    sink.sleep_until_end();
}

// Struttura principale dell'applicazione
pub struct MyApp {
    config: AppConfig,
    awaiting_confirmation: bool,
    initial_audio_played: bool,
    start_time: Instant,
    mouse_positions: Vec<egui::Pos2>,
    backup_in_progress: Arc<Mutex<bool>>,
    show_settings_dialog: bool,
    selected_source: String,
    selected_extension: String,
}

impl MyApp {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            config: config.clone(),
            selected_source: config.source_dir.clone(),
            selected_extension: config.file_extension.clone(),
            awaiting_confirmation: false,
            initial_audio_played: false,
            start_time: Instant::now(),
            mouse_positions: Vec::new(),
            backup_in_progress: Arc::new(Mutex::new(false)),
            show_settings_dialog: false,
        }
    }
}

// Implementazione di `eframe::App` per gestire l'interfaccia e gli eventi
impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // Apri la finestra a schermo intero all'inizio
        if !frame.info().window_info.fullscreen {
            frame.set_fullscreen(true);
        }

        if !self.initial_audio_played && self.start_time.elapsed() > Duration::from_millis(100) {
            play_sound("src/audio/activation_command.mp3");
            self.initial_audio_played = true;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Backup Tool");

            if ui.button("Impostazioni").clicked() {
                self.show_settings_dialog = true;
            }

            ui.label("Disegna il comando con il mouse:");
            if ctx.input(|i| i.pointer.primary_down()) {
                if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
                    self.mouse_positions.push(pos);
                }
            } else if !ctx.input(|i| i.pointer.primary_down()) && !self.mouse_positions.is_empty() {
                if !self.awaiting_confirmation && is_circle_drawn(&self.mouse_positions) {
                    play_sound("src/audio/confirmation_command.mp3");
                    self.awaiting_confirmation = true;
                    self.mouse_positions.clear();
                } else if self.awaiting_confirmation && is_horizontal_line_drawn(&self.mouse_positions) {
                    self.start_backup();
                    self.awaiting_confirmation = false;
                    self.mouse_positions.clear();
                }
            }

            if ui.button("Start Backup").clicked() {
                self.start_backup();
            }
        });

        if self.show_settings_dialog {
            egui::Window::new("Impostazioni")
                .collapsible(false)
                .resizable(false)
                .default_size((300.0, 200.0))
                .show(ctx, |ui| {
                    ui.label("Seleziona la sorgente del backup:");

                    egui::ComboBox::from_label("Sorgente")
                        .selected_text(&self.selected_source)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.selected_source, "../source_folder".to_string(), "Cartella predefinita");
                            if ui.selectable_value(&mut self.selected_source, "".to_string(), "Altra sorgente...").clicked() {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                    self.selected_source = path.display().to_string();
                                }
                            }
                        });

                    ui.label("Estensione file da includere (opzionale):");
                    ui.text_edit_singleline(&mut self.selected_extension);

                    if ui.button("Conferma").clicked() {
                        self.config.source_dir = self.selected_source.clone();
                        self.config.file_extension = self.selected_extension.clone();
                        self.config.save();
                        self.show_settings_dialog = false;
                    }
                });
        }
    }
}

impl MyApp {
    fn start_backup(&self) {
        let source_dir = self.config.source_dir.clone();
        let file_extension = if self.config.file_extension.is_empty() {
            None
        } else {
            Some(self.config.file_extension.clone())
        };
        let backup_in_progress = Arc::clone(&self.backup_in_progress);

        thread::spawn(move || {
            let mut in_progress = backup_in_progress.lock().unwrap();
            if *in_progress {
                return;
            }
            *in_progress = true;

            loop {
                let device_path = get_connected_device(0);
                if device_path.to_str().unwrap().is_empty() {
                    play_sound("src/audio/disk_not_found.mp3");
                    std::thread::sleep(Duration::from_secs(5));
                } else {
                    play_sound("src/audio/backup_started.mp3");
                    if let Err(e) = perform_backup(&source_dir, file_extension.as_deref()) {
                        println!("Errore durante il backup: {}", e);
                    } else {
                        play_sound("src/audio/backup_completed.mp3");
                    }
                    break;
                }
            }

            *backup_in_progress.lock().unwrap() = false;
            process::exit(0); // Chiude completamente l'applicazione al termine del backup
        });
    }
}
