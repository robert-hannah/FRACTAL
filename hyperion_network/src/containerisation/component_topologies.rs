// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT2
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2024 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------
//   MEMBER OF HYPERION COMPONENT NETWORK
// -----------------------------------------------------------------------------------------------------------------

// Package
use phf::phf_map;

// This uses static string slices. Basic an &str (string slice) that will live for program duration

// Consts
pub static MC_TOPOLOGY: phf::Map<&'static str, &'static str> = phf_map! {
    "name"                  => "MissionControl",
    "version"               => "MISSION CONTROL v0.2 - SIRIUS",
    "server_address"        => "127.0.0.1:8081",
    "connection_1_name"     => "TradeController",
    "connection_1_address"  => "127.0.0.1:8082",
    "connection_2_name"     => "TradeEngine",
    "connection_2_address"  => "127.0.0.1:8083"
};

pub static TC_TOPOLOGY: phf::Map<&'static str, &'static str> = phf_map! {
    "name"                  => "TradeController",
    "version"               => "TRADE CONTROLLER v0.2 - SIRIUS",
    "server_address"        => "127.0.0.1:8082",
    "connection_1_name"     => "MissionControl",
    "connection_1_address"  => "127.0.0.1:8081",
    "connection_2_name"     => "TradeEngine",
    "connection_2_address"  => "127.0.0.1:8083"
};

pub static TE_TOPOLOGY: phf::Map<&'static str, &'static str> = phf_map! {
    "name"                  => "TradeEngine",
    "version"               => "TRADE ENGINE v0.2 - SIRIUS",
    "server_address"        => "127.0.0.1:8083",
    "connection_1_name"     => "MissionControl",
    "connection_1_address"  => "127.0.0.1:8081",
    "connection_2_name"     => "Plotter",
    "connection_2_address"  => "127.0.0.1:8084"
};
