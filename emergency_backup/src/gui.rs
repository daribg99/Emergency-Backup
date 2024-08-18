use winit::{
    dpi::{LogicalPosition, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::{Window, WindowBuilder},
};
use crate::input::{handle_mouse_input, is_circle_drawn, is_horizontal_line_drawn};
use crate::backup::perform_backup;
use std::sync::{Arc, Mutex};
use native_dialog::{MessageDialog, MessageType}; // Import per gestire gli alert

pub fn create_window(event_loop: &EventLoop<()>) -> Window {
    let window = WindowBuilder::new()
        .with_title("Backup Tool")
        .build(event_loop)
        .unwrap();

    let monitor = &event_loop.primary_monitor().unwrap();

    // Ottieni le dimensioni fisiche del monitor
    let size = monitor.size();
    // Imposta la posizione della finestra nell'angolo in alto a sinistra
    window.set_outer_position(LogicalPosition::new(0, 0));
    // Imposta le dimensioni della finestra in modo che corrispondano a quelle del monitor
    window.set_inner_size(PhysicalSize::new(size.width, size.height));

    window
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

                    if !awaiting_confirmation && is_circle_drawn(&mouse_positions) {
                        MessageDialog::new()
                            .set_type(MessageType::Info)
                            .set_title("Comando Rilevato")
                            .set_text("Comando di attivazione rilevato. Disegna un tratto orizzontale per confermare il backup.")
                            .show_alert()
                            .unwrap();
                        awaiting_confirmation = true;
                        mouse_positions.clear();
                    }
                    if awaiting_confirmation && is_horizontal_line_drawn(&mouse_positions) {
                            MessageDialog::new()
                            .set_type(MessageType::Info)
                            .set_title("Backup in Corso")
                            .set_text("Conferma rilevata. Avvio del backup...")
                            .show_alert()
                            .unwrap();
                            if let Err(e) = perform_backup(&source_dir, &destination_dir) {
                                MessageDialog::new()
                                .set_type(MessageType::Error)
                                .set_title("Errore")
                                .set_text(&format!("Failed to perform backup: {}", e))
                                .show_alert()
                                .unwrap();
                            } else {
                                MessageDialog::new()
                                .set_type(MessageType::Info)
                                .set_title("Backup Completato")
                                .set_text("Backup completato con successo.")
                                .show_alert()
                                .unwrap();
                            }
                            mouse_positions.clear();
                            *control_flow = ControlFlow::Exit; // Esci dopo il backup
                        }
                }
            }
            _ => (),
        }
    });
}
