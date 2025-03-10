
// Package
use serde::Deserialize;


#[derive(Debug, Deserialize)]
pub struct Config {
    name: String,
    version: f32,
    version_title: String,
    software_collection: String,
    logging: Logging
}


#[derive(Debug, Deserialize)]
pub struct Logging {
    level: String
}
