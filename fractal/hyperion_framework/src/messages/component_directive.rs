// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComponentDirective {
    SetToActive,        // Start/resume messages to component
    SetToDormant,       // Block messages to component
    WriteToFile         // Generic statement for component to write whatever data it has to whatever file it's configured to write
}
