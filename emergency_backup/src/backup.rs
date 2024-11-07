use chrono::Local;
use fs_extra::dir::{copy, CopyOptions};
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::{Disks, System};

pub fn perform_backup(source: &str) -> Result<(), Box<dyn Error>> {
    let source_size = get_directory_size(source)?;
    let connected_device = get_connected_device(source_size);

    if connected_device.to_str().unwrap() == "" {
        return Err("No connected device found".into());
    }

    let options = CopyOptions::new();

    if !Path::new(source).exists() {
        return Err(format!("Source directory '{}' doesn't exist", source).into());
    }

    // Current date and time
    let now = Local::now();
    let backup_folder_name = format!("backup_{}", now.format("%Y-%m-%d_%H-%M-%S"));

    let backup_destination = connected_device.join(&backup_folder_name);
    fs::create_dir_all(&backup_destination)?;

    copy(source, &backup_destination, &options)?;

    println!(
        "Backup completed. Source: '{}', Destination: '{}'",
        source,
        backup_destination.to_str().unwrap()
    );
    Ok(())
}

// Retrieve the first connected device with enough space
pub fn get_connected_device(source_size: u64) -> PathBuf {
    let mut device = PathBuf::new();
    let mut sys = System::new_all();
    sys.refresh_all();

    let disks = Disks::new_with_refreshed_list();
    for disk in &disks {
        if disk.is_removable() && disk.available_space() > source_size && !disk.is_read_only() {
            device = disk.mount_point().to_path_buf();
            break;
        }
    }
    device
}

// Get the size of a directory and its subdirectories
pub fn get_directory_size(path: &str) -> Result<u64, Box<dyn Error>> {
    let mut total_size = 0;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            total_size += get_directory_size(path.to_str().unwrap())?;
        } else {
            total_size += path.metadata()?.len();
        }
    }
    Ok(total_size)
}
