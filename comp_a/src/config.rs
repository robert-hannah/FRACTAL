
// Package
use serde::Deserialize;


#[derive(Debug, Deserialize)]
pub struct Config {
    pub name: String,
    pub version: f32,
    pub version_title: String,
    pub software_collection: String,
    pub logging: Logging
}


#[derive(Debug, Deserialize)]
pub struct Logging {
    pub level: String
}
