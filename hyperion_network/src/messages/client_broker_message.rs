// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};


#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ClientBrokerMessage<T> {
    pub target_client: String,
    pub message: T,
}

impl<T> ClientBrokerMessage<T> {
    pub fn new(target_client: &str, message: T) -> Self {
        Self { 
            target_client: target_client.to_string(), 
            message 
        }
    }
}
