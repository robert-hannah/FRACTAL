// -----------------------------------------------------------------------------------------------------------------
// HYPERION COMPONENT NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::Deserialize;


#[derive(Debug, Deserialize)]
pub struct NetworkTopology {
    pub server_address: String,
    pub major_connections: Vec<Connection>,
    pub minor_connections: Vec<Connection>
}


#[derive(Debug, Deserialize, Clone)]
pub struct Connection {
    pub name: String,
    pub address: String
}
