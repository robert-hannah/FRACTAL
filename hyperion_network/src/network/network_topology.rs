// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::Deserialize;


#[derive(Debug, Deserialize)]
pub struct NetworkTopology {
    pub server_address: String,
    pub major_connections: MajorConnections,
    pub minor_connections: MinorConnections
}

#[derive(Debug, Deserialize)]
pub struct MajorConnections {
    pub connection: Vec<Connection>
}

#[derive(Debug, Deserialize)]
pub struct MinorConnections {
    pub connection: Vec<Connection>
}

#[derive(Debug, Deserialize, Clone)]
pub struct Connection {
    pub name: String,
    pub address: String
}
