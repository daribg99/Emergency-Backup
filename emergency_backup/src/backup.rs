use fs_extra::dir::{copy, CopyOptions};
use std::error::Error;

pub fn perform_backup(source: &str, destination: &str) -> Result<(), Box<dyn Error>> {
    let options = CopyOptions::new();
    copy(source, destination, &options)?;
    Ok(())
}
