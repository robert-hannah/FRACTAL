// -----------------------------------------------------------------------------------------------------------------
// HYPERION CONTAINER NETWORK
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::Deserialize;


#[derive(Debug, Deserialize)]
pub struct NetworkTopology {
    pub container_name: String,
    pub server_address: String,
    pub client_connections: ClientConnections,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ClientConnections {
    #[serde(rename = "connection")]
    pub client_connection_vec: Vec<Connection>
}

#[derive(Debug, Deserialize, Clone)]
pub struct Connection {
    pub name: String,
    pub address: String
}
