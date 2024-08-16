use winit::{
    dpi::{LogicalSize, LogicalPosition},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};
use crate::input::{handle_mouse_input, is_circle_drawn};
use crate::backup::perform_backup;
use std::sync::{Mutex, Arc};

pub fn create_window(event_loop: &EventLoop<()>) -> Window {
    WindowBuilder::new()
        .with_title("Backup Tool")
        .with_inner_size(LogicalSize::new(700.0, 500.0))
        .build(event_loop)
        .unwrap()
}

pub fn run(event_loop: EventLoop<()>, window: Window, source_dir: String, destination_dir: String) {
    let mouse_positions = Arc::new(Mutex::new(Vec::new()));
    let left_button_pressed = Arc::new(Mutex::new(false));

    let mouse_positions_clone = Arc::clone(&mouse_positions);
    let left_button_pressed_clone = Arc::clone(&left_button_pressed);

    let mut awaiting_confirmation = false; // Stato per attendere conferma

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
                handle_mouse_input(button, state, &mut left_button_pressed);

                if state == winit::event::ElementState::Released && button == winit::event::MouseButton::Left {
                    // Reset delle posizioni del mouse quando il bottone sinistro viene rilasciato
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
                    let logical_position: LogicalPosition<f64> = position.to_logical(window.scale_factor());
                    let mut mouse_positions = mouse_positions_clone.lock().unwrap();
                    mouse_positions.push(logical_position);

                    if is_circle_drawn(&mouse_positions) {
                        if awaiting_confirmation {
                            println!("Conferma rilevata. Avvio del backup...");
                            if let Err(e) = perform_backup(&source_dir, &destination_dir) {
                                eprintln!("Failed to perform backup: {}", e);
                            } else {
                                println!("Backup completato con successo");
                            }
                            *control_flow = ControlFlow::Exit; // Esci dopo il backup
                        } else {
                            println!("Comando di attivazione rilevato. Disegna un altro cerchio per confermare il backup.");
                            awaiting_confirmation = true;
                        }
                        mouse_positions.clear(); // Reset delle posizioni del mouse dopo il backup
                    }
                }
            }
            _ => (),
        }
    });
}
