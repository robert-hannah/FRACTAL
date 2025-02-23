// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, de::DeserializeOwned};
use serde_json;


// Serialises any message into a byte vector (JSON format).
pub fn serialise_message<T: Serialize>(msg: &T) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(msg)
}

// Deserialises a byte slice into any message type.
pub fn deserialise_message<T: DeserializeOwned>(data: &[u8]) -> Result<T, serde_json::Error> {
    serde_json::from_slice(data)
}

// Usage:
// Serialize
// let serialized = serialise_message(&msg).expect("Serialization failed");
// println!("Serialized: {:?}", serialized);

// // Deserialize
// let deserialized: ComponentMessage = deserialise_message(&serialized).expect("Deserialization failed");
// println!("Deserialized: {:?}", deserialized);
