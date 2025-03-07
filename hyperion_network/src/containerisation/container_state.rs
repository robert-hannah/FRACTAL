// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

#[repr(usize)]
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub enum ContainerState {
    Running             = 0,
    MissingConnections  = 1,
    DeadComponent       = 2,
    ShuttingDown        = 3,
    Closed              = 4
}

impl From<usize> for ContainerState {
    fn from(value: usize) -> Self {
        match value {
            0 => ContainerState::Running,
            1 => ContainerState::MissingConnections,
            2 => ContainerState::DeadComponent,
            3 => ContainerState::ShuttingDown,
            4 => ContainerState::Closed,
            _ => panic!("Invalid component state value"),
        }
    }
}
