// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::containerisation::container_state::ContainerState;


#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ContainerDirective {
    Shutdown,                                   // Shutdown local container
    SystemShutdown,                             // Shutdown command that is propaged through the container network
    RetryAllConnections,                        // Retries any broken connections
    Heartbeat,                                  // Container heartbeat
    FriendStateRequest,                         // Request the state of a friend container
    StateResponse           (ContainerState),   // Response to a container state request
}
