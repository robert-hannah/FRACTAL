// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::time::{SystemTime, UNIX_EPOCH};

// Package
// use chrono::DateTime;

pub fn get_current_epoch_time_ms() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_millis() as u64,
        Err(_) => {
            log::error!("System time is before the UNIX epoch.");
            0
        }
    }
}

// pub fn convert_kraken_time_to_epoch_seconds(timestamp: &str) -> Option<u32> {
//     // Parse the ISO 8601 timestamp
//     match DateTime::parse_from_rfc3339(timestamp) {
//         Ok(parsed_time) => {
//             // Convert to UTC and get the timestamp as seconds since epoch
//             Some(parsed_time.timestamp() as u32)
//         },
//         Err(e) => {
//             eprintln!("Failed to parse timestamp: {}", e);
//             None
//         }
//     }
// }
