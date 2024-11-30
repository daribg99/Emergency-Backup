use std::thread;
use emergency_backup::event_manager;
use emergency_backup::gui;

fn main() {
    // Start the GUI in the main thread
    gui::start_gui();

    // Spawn a new thread to handle events
    let events =  thread::spawn(|| {
        event_manager::manage_events();

        // A loop to keep the event management running
        loop {
            thread::sleep(std::time::Duration::from_secs(1));
        }
    });

    println!("Starting event manager");

    // Keep the main thread alive until the event manager thread is done
    events.join().unwrap();
    
}
