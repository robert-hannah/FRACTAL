// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::path::PathBuf;
use std::fs::File; 
use std::io::Read;
use std::sync::Arc as StdArc;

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
