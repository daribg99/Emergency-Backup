use eframe::egui::Pos2;

pub fn is_circle_drawn(positions: &[Pos2]) -> bool {
    if positions.len() < 10 {
        return false;
    }

    let sum_x: f32 = positions.iter().map(|pos| pos.x).sum();
    let sum_y: f32 = positions.iter().map(|pos| pos.y).sum();
    let center_x = sum_x / positions.len() as f32;
    let center_y = sum_y / positions.len() as f32;

    let avg_radius: f32 = positions
        .iter()
        .map(|pos| ((pos.x - center_x).powi(2) + (pos.y - center_y).powi(2)).sqrt())
        .sum::<f32>()
        / positions.len() as f32;

    let tolerance = avg_radius * 0.3;
    positions.iter().all(|pos| {
        let distance = ((pos.x - center_x).powi(2) + (pos.y - center_y).powi(2)).sqrt();
        (distance - avg_radius).abs() < tolerance
    })
}

pub fn is_horizontal_line_drawn(positions: &[Pos2]) -> bool {
    if positions.len() < 2 {
        return false;
    }

    let first_pos = positions.first().unwrap();
    let last_pos = positions.last().unwrap();

    let tolerance = 10.0;
    let is_horizontal = (last_pos.y - first_pos.y).abs() < tolerance;

    // Verifica che il movimento sia stato principalmente orizzontale e abbastanza lungo
    let is_long_enough = (last_pos.x - first_pos.x).abs() > 200.0;

    is_horizontal && is_long_enough
}
