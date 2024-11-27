use std::{env, fs};
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Default)]
pub struct Config {
    pub source: String,
    pub extension: String,
}

impl Config {
    /// Saves the current configuration to the `config.json` file
    pub fn save(&self) {
        // Get the path to the config file
        let config_path = Config::get_path();
        
        // Attempt to write the serialized configuration to the file
        if let Err(e) = fs::write(&config_path, serde_json::to_string(&self).unwrap()) {
            eprintln!("Failed to save config: {:?}", e); // Print an error message if saving fails
        }
    }

    /// Loads the configuration from the `config.json` file, or saves the current configuration if the file does not exist
    pub fn load(&mut self) {
        let config_path = Config::get_path();

        // Try to read the content of the config file
        match fs::read_to_string(&config_path) {
            Ok(content) => {
                // If the file is read successfully, attempt to deserialize the content into a Config struct
                if let Ok(config) = serde_json::from_str::<Config>(&content) {
                    self.source = config.source;
                    self.extension = config.extension;
                }
            }
            Err(_e) => {
                // If the file is not found or is invalid, print an error and save the default configuration
                eprintln!("Config file not found or invalid. Saving default config.");
                self.save();
            }
        }
    }

    /// Returns the path of the `config.json` file
    pub fn get_path() -> PathBuf {
        // Get the current working directory and join it with "config.json" to form the full path
        let src_path = env::current_dir().expect("Failed to get current working directory");
        src_path.join("config.json")
    }
}
