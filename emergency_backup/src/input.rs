use winit::dpi::LogicalPosition;
use winit::event::{ElementState, MouseButton};
use std::sync::MutexGuard;

pub fn handle_mouse_input(button: MouseButton, state: ElementState, left_button_pressed: &mut MutexGuard<bool>) {
    match (state, button) {
        (ElementState::Pressed, MouseButton::Left) => {
            **left_button_pressed = true;
        }
        (ElementState::Released, MouseButton::Left) => {
            **left_button_pressed = false;
        }
        _ => (),
    }
}

pub fn is_circle_drawn(positions: &[LogicalPosition<f64>]) -> bool {
    if positions.len() < 10 {
        return false;
    }

    let sum_x: f64 = positions.iter().map(|pos| pos.x).sum();
    let sum_y: f64 = positions.iter().map(|pos| pos.y).sum();
    let center_x = sum_x / positions.len() as f64;
    let center_y = sum_y / positions.len() as f64;

    let avg_radius: f64 = positions
        .iter()
        .map(|pos| ((pos.x - center_x).powi(2) + (pos.y - center_y).powi(2)).sqrt())
        .sum::<f64>()
        / positions.len() as f64;

    let tolerance = avg_radius * 0.3;
    positions.iter().all(|pos| {
        let distance = ((pos.x - center_x).powi(2) + (pos.y - center_y).powi(2)).sqrt();
        (distance - avg_radius).abs() < tolerance
    })
}

// Nuova funzione per verificare se un tratto orizzontale è stato disegnato
pub fn is_horizontal_line_drawn(positions: &[LogicalPosition<f64>]) -> bool {
    if positions.len() < 2 {
        return false; // Non abbastanza punti per un tratto
    }

    let first_pos = positions.first().unwrap();
    let last_pos = positions.last().unwrap();

    let tolerance = 10.0; // Tolleranza per la verifica di un tratto orizzontale

    // Verifica se il movimento è stato principalmente orizzontale
    let is_horizontal = (last_pos.y - first_pos.y).abs() < tolerance;
    let is_long_enough = (last_pos.x - first_pos.x).abs() > 400.0; // Controlla che il tratto sia sufficientemente lungo

    is_horizontal && is_long_enough
}
