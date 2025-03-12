// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ComponentDirective {
    SetToDormant,       // Stop giving component inputs
    SetToActive         // Start/resume component inputs
}
