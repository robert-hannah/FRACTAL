// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::time::{SystemTime, UNIX_EPOCH};

// Package
use chrono::DateTime;


pub fn get_current_epoch_time() -> u32 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            duration.as_secs() as u32
        },
        Err(_) => {
            log::error!("System time is before the UNIX epoch.");
            0
        }
    }
}

pub fn convert_kraken_time_to_epoch_seconds(timestamp: &str) -> Option<u32> {
    // Parse the ISO 8601 timestamp
    match DateTime::parse_from_rfc3339(timestamp) {
        Ok(parsed_time) => {
            // Convert to UTC and get the timestamp as seconds since epoch
            Some(parsed_time.timestamp() as u32)
        },
        Err(e) => {
            eprintln!("Failed to parse timestamp: {}", e);
            None
        }
    }
}
