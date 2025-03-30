// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};


#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum ComponentState {
    Active              = 0,  // Component is running       
    Dormant             = 1,  // Component has been set to dormant, not accepting comms
    Dead                = 2,  // Component is dead but can be restarted
}
