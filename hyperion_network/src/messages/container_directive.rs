// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

// Local
use crate::containerisation::container_state::ContainerState;

// Recipient container will know which container the message is from

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ContainerDirective {
    Heartbeat,                                      // Timestamp only relevant on arrival so probs not needed
    ShutdownCommand,                                // Shutdown fellow container
    RestartCommand,                                 // Restart fellow container
    ContainerStateRequest,                          // Request the state of a container
    ContainerStateResponse  (ContainerState),       // Response to a container state request
}
