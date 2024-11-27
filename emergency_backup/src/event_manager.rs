use rdev::{listen, Event, EventType};
use std::sync::{Arc, Mutex};
use std::thread;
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
    let path = "src/audio/";
    let sound = format!("{}{}", path, sound);
    let file = BufReader::new(File::open(sound).unwrap());
    // Decode the audio file into a format that can be played
    let source = Decoder::new(file).unwrap();
    sink.append(source);
    sink.sleep_until_end();
}

// A struct to manage the detection state (if the rectangle is detected)
#[derive(Default)]
struct DetectionState {
    rectangle_detected: bool, // Flag to track if the rectangle shape has been detected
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
            drop(tracker); // Release the lock as soon as possible

            // Handle different statuses resulting from the tracker update
            match status {
                // If the rectangle shape is completed, handle the detection
                Status::RectangleShapeCompleted => handle_rectangle(&detection_state_clone),
                // If the dash shape is completed, handle the confirmation
                Status::DashShapeCompleted => handle_dash(&detection_state_clone),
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

// Function to handle rectangle detection
fn handle_rectangle(detection_state: &Arc<Mutex<DetectionState>>) {
    // Lock the detection state to check and update it
    let mut state = detection_state.lock().unwrap();
    // If the rectangle is not yet detected, process the command
    if !state.rectangle_detected {
        println!("Activation command detected. Playing backup draw sound...");
        play_sound("confirmation_command.mp3"); // Play a sound indicating the activation
        state.rectangle_detected = true; // Mark the rectangle as detected
    }
}

// Function to handle the confirmation dash and start the backup process
fn handle_dash(detection_state: &Arc<Mutex<DetectionState>>) {
    // Lock the detection state to check if the rectangle was detected
    let state = detection_state.lock().unwrap();
    // If the rectangle was detected, proceed with the backup process
    if state.rectangle_detected {
        println!("Confirmation command detected. Starting backup...");
        // Spawn a new thread to perform the backup
        thread::spawn(|| {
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
        });
    }
}
