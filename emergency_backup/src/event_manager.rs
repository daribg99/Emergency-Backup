use rdev::{listen, Event, EventType};
use std::sync::{Arc, Mutex};
use std::fs::File;
use std::io::BufReader;
use rodio::{Decoder, OutputStream, Sink};
use crate::input::{Tracker, Coordinate, Status};
use crate::backup::perform_backup;

pub fn play_sound(sound: &str) {    
    // Try to get the default output stream (the device's sound system)
    let (_stream, stream_handle) = OutputStream::try_default().unwrap();
     // Create a new Sink (a wrapper that controls playback of an audio source)
    let sink = Sink::try_new(&stream_handle).unwrap();

    let sound_path = if cfg!(debug_assertions) {
        std::path::Path::new("src/audio").join(sound)
    } else {
        let exe_path = std::env::current_exe().unwrap();
        exe_path.parent().unwrap().join("audio").join(sound)
    };

    let file = BufReader::new(File::open(&sound_path).expect("Audio file not found"));
    let source = Decoder::new(file).expect("Failed to decode audio");
    sink.append(source);
    sink.sleep_until_end();
}


// A struct to manage if the activation shape is detected
#[derive(Default)]
struct DetectionState {
    activation_detected: bool, // Flag to track if the activation shape has been detected
}

pub fn manage_events() {
    // Retrieve the display size, handling errors if retrieval fails
    let size = match rdev::display_size() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error retrieving display size: {:?}", e);
            return;
        }
    };

    // Shared state for mouse tracking (using Arc and Mutex for safe concurrent access)
    let tracker = Arc::new(Mutex::new(Tracker::new(size.0 as i32, size.1 as i32)));

    // Shared state for rectangle detection
    let detection_state = Arc::new(Mutex::new(DetectionState::default()));

    // Cloning the `Arc` for use within the callback closure
    let tracker_clone = Arc::clone(&tracker);
    let detection_state_clone = Arc::clone(&detection_state);

    // Callback function to handle mouse events (e.g., mouse movement)
    let callback = move |event: Event| {
        // Handle mouse movement events
        if let EventType::MouseMove { x, y } = event.event_type {
            // Create a coordinate from the mouse position
            let point = Coordinate {
                x: x.trunc() as i32,
                y: y.trunc() as i32,
            };
            
            // Lock the tracker and update it with the new point, then release the lock
            let mut tracker = tracker_clone.lock().unwrap();
            let status = tracker.update(point);
            drop(tracker);

            // Handle different statuses resulting from the tracker update
            match status {
                // If the activation shape is completed, handle the detection
                Status::ActivationShapeCompleted => handle_activation(&detection_state_clone),
                // If the confirmation shape is completed, handle the confirmation
                Status::ConfirmationShapeCompleted => handle_confirmation(&detection_state_clone),
                // No action for other statuses
                _ => {}
            }
        }
    };

    // Start listening for events using the callback
    if let Err(error) = listen(callback) {
        eprintln!("Error: {:?}", error); // Print error if event listener fails
    }
}

// Function to handle activation shape detection
fn handle_activation(detection_state: &Arc<Mutex<DetectionState>>) {
    // Lock the detection state to check and update it
    let mut state = detection_state.lock().unwrap();
    // If the activation shape is not yet detected, process the command
    if !state.activation_detected {
        println!("Activation command detected. Playing backup draw sound...");
        play_sound("confirmation_command.mp3"); // Play a sound indicating the activation
        state.activation_detected = true; // Mark the activation shape as detected
    }
}

// Function to handle the confirmation shape detection and start the backup process
fn handle_confirmation(detection_state: &Arc<Mutex<DetectionState>>) {
    let mut state = detection_state.lock().unwrap();
    if state.activation_detected {
        println!("Confirmation command detected. Starting backup...");
        play_sound("backup_started.mp3"); // Play sound indicating the backup is starting
        match perform_backup() {
            // If backup succeeds, play the success sound
            Ok(_) => {
                println!("Backup done.");
                play_sound("backup_completed.mp3");
            }
            // If backup fails, print an error message
            Err(e) => {
                eprintln!("Backup failed: {:?}", e);
            }
        }
        state.activation_detected = false; // Reset the detection state after backup
    }
}
