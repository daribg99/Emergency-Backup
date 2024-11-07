use chrono::Local;
use fs_extra::dir::{copy, CopyOptions};
use std::error::Error;
use std::fs;

pub fn perform_backup(source: &str, destination: &str) -> Result<(), Box<dyn Error>> {
    let options = CopyOptions::new();

    // Check if source directory exists
    if !std::path::Path::new(source).exists() {
        return Err(format!("Source directory '{}' does not exist", source).into());
    }

    let now = Local::now();

    // Create backup folder name
    let backup_folder_name = format!("backup_{}", now.format("%Y-%m-%d_%H-%M-%S"));
    let backup_destination = std::path::Path::new(destination).join(backup_folder_name);
    fs::create_dir_all(&backup_destination)?;

    copy(source, &backup_destination, &options)?;

    Ok(())
}
