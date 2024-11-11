use crate::backup::{get_connected_device, perform_backup};
use crate::input::{is_circle_drawn, is_horizontal_line_drawn};

use eframe::egui::{self, Button};
use rodio::{Decoder, OutputStream, Sink};
use serde::{Deserialize, Serialize};

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Serialize, Deserialize, Default, Clone)]
struct AppConfig {
    source_dir: String,
    file_extension: String,
}

impl AppConfig {
    fn load() -> Self {
        if Path::new("config.json").exists() {
            let file = File::open("config.json").expect("Unable to open configuration file");
            serde_json::from_reader(file).expect("Configuration file parsing error")
        } else {
            Self::default()
        }
    }

    fn save(&self) {
        let file = File::create("config.json").expect("Unable to create configuration file");
        serde_json::to_writer_pretty(file, self).expect("Error saving configuration");
    }
}

fn play_sound(file_path: &str) {
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let sink = Sink::try_new(&stream_handle).unwrap();

    let file = BufReader::new(File::open(file_path).unwrap());
    let source = Decoder::new(file).unwrap();
    sink.append(source);

    sink.sleep_until_end();
}

pub struct MyApp {
    config: AppConfig,
    start_time: Instant,
    mouse_positions: Vec<egui::Pos2>,
    backup_in_progress: Arc<Mutex<bool>>,
    show_settings_dialog: bool,
    selected_source: String,
    selected_extension: String,
    window_initialized: bool,
    initial_audio_played: bool,
    awaiting_confirmation: bool,
    backup_started: bool,
}

impl MyApp {
    pub fn new() -> Self {
        let config = AppConfig::load();
        Self {
            config: config.clone(),
            selected_source: config.source_dir.clone(),
            selected_extension: config.file_extension.clone(),
            start_time: Instant::now(),
            mouse_positions: Vec::new(),
            backup_in_progress: Arc::new(Mutex::new(false)),
            show_settings_dialog: false,
            window_initialized: false,
            initial_audio_played: false,
            awaiting_confirmation: false,
            backup_started: false,
        }
    }
}

// Implementazione di `eframe::App` per gestire l'interfaccia e gli eventi
impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.window_initialized {
                if !self.initial_audio_played
                    && self.start_time.elapsed() > Duration::from_millis(100)
                {
                    play_sound("src/audio/activation_command.mp3");
                    self.initial_audio_played = true;
                }
            }
            self.window_initialized = true;

            ui.horizontal(|ui| {
                if ui
                    .add(Button::new("Settings").min_size(egui::vec2(100.0, 40.0)))
                    .clicked()
                {
                    self.show_settings_dialog = true;
                }
                ui.add_space(10.0);
                if ui
                    .add(Button::new("Start Backup").min_size(egui::vec2(100.0, 40.0)))
                    .clicked()
                {
                    self.start_backup();
                }
            });

            ui.vertical_centered(|ui| {
                ui.heading("Draw the activation command using the mouse:");
            });

            if ctx.input(|i| i.pointer.primary_down()) {
                if let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) {
                    self.mouse_positions.push(pos);
                }
                if !self.mouse_positions.is_empty() && !self.backup_started {
                    if !self.awaiting_confirmation && is_circle_drawn(&self.mouse_positions) {
                        play_sound("src/audio/confirmation_command.mp3");
                        self.awaiting_confirmation = true;
                    } else if self.awaiting_confirmation
                        && is_horizontal_line_drawn(&self.mouse_positions)
                    {
                        self.start_backup();
                        self.awaiting_confirmation = false;
                        self.backup_started = true;
                    }
                }
            } else {
                self.mouse_positions.clear();
            }
        });

        if self.show_settings_dialog {
            egui::Window::new("Settings")
                .collapsible(false)
                .resizable(false)
                .default_pos(egui::Pos2::new(10.0, 60.0))
                .show(ctx, |ui| {
                    ui.add_space(10.0);
                    ui.label("Select backup source:");
                    ui.add_space(5.0);
                    egui::ComboBox::from_label("")
                        .selected_text(&self.selected_source)
                        .show_ui(ui, |ui| {
                            if ui
                                .selectable_value(
                                    &mut self.selected_source,
                                    "".to_string(),
                                    "Select source...",
                                )
                                .clicked()
                            {
                                if let Some(path) = rfd::FileDialog::new().pick_folder() {
                                    self.selected_source = path.display().to_string();
                                }
                            }
                        });
                    ui.add_space(20.0);
                    ui.label("File extension to include (optional):");
                    ui.add_space(5.0);
                    ui.text_edit_singleline(&mut self.selected_extension);
                    ui.add_space(20.0);
                    ui.vertical_centered(|ui| {
                        if ui.button("Confirm").clicked() {
                            self.config.source_dir = self.selected_source.clone();
                            self.config.file_extension = self.selected_extension.clone();
                            self.config.save();
                            self.show_settings_dialog = false;
                        }
                    });
                    ui.add_space(10.0);
                });
        }
    }
}

impl MyApp {
    fn start_backup(&self) {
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
                    continue;
                }

                let config = AppConfig::load();
                let source_dir = config.source_dir.clone();

                if !Path::new(&source_dir).exists() {
                    play_sound("src/audio/valid_folder.mp3");
                    std::thread::sleep(Duration::from_secs(5));
                    continue;
                }

                play_sound("src/audio/backup_started.mp3");

                if let Err(e) = perform_backup(&source_dir, file_extension.as_deref()) {
                    println!("Errore durante il backup: {}", e);
                } else {
                    play_sound("src/audio/backup_completed.mp3");
                }
                break;
            }

            *backup_in_progress.lock().unwrap() = false;
            std::process::exit(0);
        });
    }
}
