mod backup;
mod gui;
mod input;

use winit::event_loop::EventLoop;

fn main() {
    let event_loop = EventLoop::new();
    let window = gui::create_window(&event_loop);

    let source_directory = "../source_folder".to_string();
    let destination_directory = "../destination_folder".to_string();

    gui::run(event_loop, window, source_directory, destination_directory);
}
