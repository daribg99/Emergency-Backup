use chrono::Local;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::{Disks, System};

pub fn perform_backup(source: &str, file_extension: Option<&str>) -> Result<(), Box<dyn Error>> {
    // Controlla che la directory di origine esista
    if !Path::new(source).exists() {
        return Err(format!("Source directory '{}' doesn't", source).into());
    }

    // Calcola la dimensione della directory di origine o dei file con estensione specificata
    let source_size = get_directory_size(source, file_extension)?;
    // Trova un dispositivo con spazio sufficiente per eseguire il backup
    let connected_device = get_connected_device(source_size);

    // Verifica che il dispositivo di destinazione sia stato trovato
    if connected_device.as_os_str().is_empty() {
        return Err("No available external disk found".into());
    }

    // Genera il nome della cartella di backup basato sulla data e ora attuali
    let now = Local::now();
    let backup_folder_name = format!("backup_{}", now.format("%Y-%m-%d_%H-%M-%S"));
    let backup_destination = connected_device.join(&backup_folder_name);

    // Crea la cartella di destinazione
    fs::create_dir_all(&backup_destination)?;

    // Recupera i file da copiare in base all'estensione
    let files_to_backup = get_files_with_extension(source, file_extension)?;

    // Copia i file selezionati nella destinazione
    for file in files_to_backup {
        let relative_path = file.strip_prefix(source).unwrap();
        let destination_path = backup_destination.join(relative_path);

        // Crea la directory di destinazione se non esiste
        if let Some(parent) = destination_path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Copia il file
        fs::copy(&file, &destination_path)?;
    }

    println!(
        "Backup completato con successo. Origine: '{}', Destinazione: '{}'",
        source,
        backup_destination.to_str().unwrap()
    );

    Ok(())
}

// Trova il primo dispositivo con spazio sufficiente
pub fn get_connected_device(source_size: u64) -> PathBuf {
    let mut device = PathBuf::new();
    let mut sys = System::new_all();
    sys.refresh_all();
    
    let disks = Disks::new_with_refreshed_list();
    for disk in &disks {
        if disk.is_removable() && disk.available_space() > source_size && !disk.is_read_only() {
            device = disk.mount_point().to_path_buf();
            println!("Dispositivo di backup rilevato: {:?}", device);
            break;
        }
    }

    if device.as_os_str().is_empty() {
        println!("Nessun dispositivo esterno disponibile per il backup.");
    }
    
    device
}

// Calcola la dimensione di una directory o dei file con un'estensione specifica
pub fn get_directory_size(path: &str, extension: Option<&str>) -> Result<u64, Box<dyn Error>> {
    let mut total_size = 0;

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            total_size += get_directory_size(path.to_str().unwrap(), extension)?;
        } else {
            if let Some(ext) = extension {
                if path.extension().map_or(false, |e| e == ext) {
                    total_size += path.metadata()?.len();
                }
            } else {
                total_size += path.metadata()?.len();
            }
        }
    }

    Ok(total_size)
}

// Funzione per ottenere i file con un'estensione specifica in una directory
fn get_files_with_extension(source: &str, extension: Option<&str>) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut files_to_backup = Vec::new();

    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            files_to_backup.extend(get_files_with_extension(path.to_str().unwrap(), extension)?);
        } else {
            if let Some(ext) = extension {
                if path.extension().map_or(false, |e| e == ext) {
                    files_to_backup.push(path);
                }
            } else {
                // Se non è specificata alcuna estensione, includi tutti i file
                files_to_backup.push(path);
            }
        }
    }

    Ok(files_to_backup)
}
