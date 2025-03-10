// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::fs;
use std::path::{Path, PathBuf};
use std::{fs::File, io::Read, sync::Arc as StdArc};

// Package
use serde_xml_rs::from_str;
use serde::de::DeserializeOwned;


pub fn load_config<T: DeserializeOwned>(absolute_file_path: PathBuf) -> Result<StdArc<T>, Box<dyn std::error::Error>> {
    let mut file = File::open(absolute_file_path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let config: T = from_str(&contents)?;
    Ok(StdArc::new(config))
}


pub fn resolve_path(relative_path: &str) -> Result<PathBuf, std::io::Error> {
    let path = Path::new(relative_path);

    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }

    match fs::canonicalize(path) {
        Ok(abs_path) => Ok(abs_path),
        Err(_) => panic!("Missing config!")
    }
}
