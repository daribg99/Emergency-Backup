use rodio::{Decoder, OutputStream, Sink};
use std::fs::File;
use std::io::BufReader;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::backup::{get_connected_device, perform_backup};
use crate::input::{handle_mouse_input, is_circle_drawn, is_horizontal_line_drawn};
use winit::{
    dpi::{LogicalPosition, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};

// Play sound file
fn play_sound(file_path: &str) {
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
    let sink = Sink::try_new(&stream_handle).unwrap();

    let file = BufReader::new(File::open(file_path).unwrap());
    let source = Decoder::new(file).unwrap();
    sink.append(source);

    sink.sleep_until_end();
}

pub fn create_window(event_loop: &EventLoop<()>) -> Window {
    let window = WindowBuilder::new()
        .with_title("Backup Tool")
        .build(event_loop)
        .unwrap();

    let monitor = &event_loop.primary_monitor().unwrap();

    // Fullscreen window
    let size = monitor.size();
    window.set_outer_position(LogicalPosition::new(0, 0));
    window.set_inner_size(PhysicalSize::new(size.width, size.height));

    window
}

pub fn run(event_loop: EventLoop<()>, window: Window, source_dir: String) {
    let mouse_positions = Arc::new(Mutex::new(Vec::new()));
    let left_button_pressed = Arc::new(Mutex::new(false));
    let control_flow = Arc::new(Mutex::new(ControlFlow::Wait)); // ControlFlow shared between the event loop and the main thread

    let mouse_positions_clone = Arc::clone(&mouse_positions);
    let left_button_pressed_clone = Arc::clone(&left_button_pressed);
    let control_flow_clone = Arc::clone(&control_flow);

    let mut awaiting_confirmation = false;
    let mut initial_audio_played = false; // Flag to ensure initial audio is played only once
    let start_time = Instant::now(); 

    event_loop.run(move |event, _, control_flow_ref| {
        // Delay initial audio
        if !initial_audio_played && start_time.elapsed() > Duration::from_millis(100) {
            play_sound("src/audio/activation_command.mp3");
            initial_audio_played = true;
        }

        *control_flow_ref = *control_flow.lock().unwrap(); // Update the control flow

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow_ref = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::MouseInput { state, button, .. },
                ..
            } => {
                let mut left_button_pressed = left_button_pressed_clone.lock().unwrap();
                handle_mouse_input(button, state, &mut left_button_pressed);

                if state == winit::event::ElementState::Released
                    && button == winit::event::MouseButton::Left
                {
                    // Reset the mouse positions when the left button is released
                    let mut mouse_positions = mouse_positions_clone.lock().unwrap();
                    mouse_positions.clear();
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CursorMoved { position, .. },
                ..
            } => {
                let left_button_pressed = *left_button_pressed_clone.lock().unwrap();
                if left_button_pressed {
                    let logical_position: LogicalPosition<f64> =
                        position.to_logical(window.scale_factor());
                    let mut mouse_positions = mouse_positions_clone.lock().unwrap();
                    mouse_positions.push(logical_position);

                    if !awaiting_confirmation && is_circle_drawn(&mouse_positions) {
                        play_sound("src/audio/confirmation_command.mp3");

                        awaiting_confirmation = true;
                        mouse_positions.clear();
                    }
                    if awaiting_confirmation && is_horizontal_line_drawn(&mouse_positions) {
                        // Start the backup process
                        let source_dir_clone = source_dir.clone();
                        let control_flow_clone = Arc::clone(&control_flow_clone);

                        thread::spawn(move || {
                            loop {
                                // Check if a connected device is available for backup
                                let device_path = get_connected_device(0); // Assume 0 size for initial check
                                if device_path.to_str().unwrap() == "" {
                                    // No device found 
                                    play_sound("src/audio/disk_not_found.mp3");
                                    std::thread::sleep(std::time::Duration::from_secs(5));
                                } else {
                                    // Device detected, proceed with backup
                                    play_sound("src/audio/backup_started.mp3");

                                    if let Err(e) = perform_backup(&source_dir_clone) {
                                        println!("Errore durante il backup: {}", e);
                                    } else {
                                        play_sound("src/audio/backup_completed.mp3");

                                        // Set ControlFlow to Exit after completion
                                        let mut control_flow = control_flow_clone.lock().unwrap();
                                        *control_flow = ControlFlow::Exit;
                                    }
                                    break; // Exit the loop after backup completes
                                }
                            }
                        });

                        mouse_positions.clear();
                    }
                }
            }
            _ => (),
        }
    });
}
