// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde_json;

// Local
use crate::topics::component_message::ComponentMessage;


pub fn serialise_message(msg: &ComponentMessage) -> Vec<u8> {
    serde_json::to_vec(msg).unwrap()
}

pub fn deserialise_message(data: &[u8]) -> ComponentMessage {
    serde_json::from_slice(data).unwrap()
}
