mod backup;
mod gui;
mod utils;

use std::sync::{Arc, Mutex};
use winit::{
    dpi::LogicalPosition,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

fn main() {
    let (source, destination) = utils::read_source_destination_paths();

    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Backup Application")
        .build(&event_loop)
        .unwrap();


    let mouse_positions = Arc::new(Mutex::new(Vec::new()));
    let left_button_pressed = Arc::new(Mutex::new(false));

    let mouse_positions_clone = Arc::clone(&mouse_positions);
    let left_button_pressed_clone = Arc::clone(&left_button_pressed);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                println!("Finestra chiusa");
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::MouseInput { state, button, .. },
                ..
            } => {
                let mut left_button_pressed = left_button_pressed_clone.lock().unwrap();
                gui::handle_mouse_input(button, state, &mut left_button_pressed);
            }
            Event::WindowEvent {
                event: WindowEvent::CursorMoved { position, .. },
                ..
            } => {
                let left_button_pressed = *left_button_pressed_clone.lock().unwrap();
                if left_button_pressed {
                    let logical_position: LogicalPosition<f64> = position.to_logical(window.scale_factor());
                    let mut mouse_positions = mouse_positions_clone.lock().unwrap();
                    mouse_positions.push(logical_position);

                    println!("Mouse position: {:?}", logical_position);

                    if gui::is_circle_drawn(&mouse_positions) {
                        println!("Comando di attivazione rilevato");
                        if let Err(e) = backup::perform_backup(&source, &destination) {
                            eprintln!("Failed to perform backup: {}", e);
                        } else {
                            println!("Backup completed successfully");
                        }
                        // Pulisce le posizioni del mouse dopo l'attivazione del comando

                        mouse_positions.clear();
                    }
                }
            }
            _ => (),
        }
    });
}
