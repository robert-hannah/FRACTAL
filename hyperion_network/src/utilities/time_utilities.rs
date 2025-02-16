// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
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
