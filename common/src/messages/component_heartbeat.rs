// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Deserialize, Serialize};

// Local
use crate::utilities::time_utils::get_current_epoch_time;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ComponentHeartbeat {
    pub name: String,
    pub timestamp: u32
}

impl ComponentHeartbeat {
    pub fn create_heartbeat(name: String) -> Self {
        Self {
            name,
            timestamp: get_current_epoch_time()
        }
    }
}
