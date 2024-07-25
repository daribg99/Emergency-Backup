use winit::dpi::LogicalPosition;
use winit::event::{ElementState, MouseButton};
use std::sync::MutexGuard;

pub fn handle_mouse_input(button: MouseButton, state: ElementState, left_button_pressed: &mut MutexGuard<bool>) {
    match (state, button) {
        (ElementState::Pressed, MouseButton::Left) => {
            **left_button_pressed = true;
            println!("Left mouse button pressed");
        }
        (ElementState::Released, MouseButton::Left) => {
            **left_button_pressed = false;
            println!("Left mouse button released");
        }
        _ => (),
    }
}

pub fn is_circle_drawn(positions: &[LogicalPosition<f64>]) -> bool {
    if positions.len() < 10 {
        return false;
    }

    // Calcola il centro del cerchio approssimato
    let sum_x: f64 = positions.iter().map(|pos| pos.x).sum();
    let sum_y: f64 = positions.iter().map(|pos| pos.y).sum();
    let center_x = sum_x / positions.len() as f64;
    let center_y = sum_y / positions.len() as f64;

    // Calcola il raggio medio
    let avg_radius: f64 = positions
        .iter()
        .map(|pos| ((pos.x - center_x).powi(2) + (pos.y - center_y).powi(2)).sqrt())
        .sum::<f64>()
        / positions.len() as f64;

    // Verifica che tutte le posizioni siano ad una distanza approssimativa dal centro
    let tolerance = avg_radius * 0.3;
    positions.iter().all(|pos| {
        let distance = ((pos.x - center_x).powi(2) + (pos.y - center_y).powi(2)).sqrt();
        (distance - avg_radius).abs() < tolerance
    })
}
