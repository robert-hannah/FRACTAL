// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde_json;

// Local
use crate::messages::container_message::ComponentMessage;


pub fn serialise_message(msg: &ComponentMessage) -> Vec<u8> {
    serde_json::to_vec(msg).unwrap()
}

pub fn deserialise_message(data: &[u8]) -> ComponentMessage {
    serde_json::from_slice(data).unwrap()
}
