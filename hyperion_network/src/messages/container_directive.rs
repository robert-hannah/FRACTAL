// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::containerisation::container_state::ContainerState;

// Recipient container will know which container the message is from

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContainerDirective {
    // Local
    RetryMinorConnections,                      // Retries broken minor connections
    RetryMajorConnections,                      // Retries broken major connections
    RetryAllConnections,                        // Retries any broken connections
    Shutdown,                                   // Shutdown local container
    // Network
    Heartbeat,                                  // Container heartbeat
    SystemShutdown,                             // Shutdown command that is propaged through the container network
    FriendStateRequest,                         // Request the state of a friend container
    StateResponse           (ContainerState),   // Response to a container state request
}
