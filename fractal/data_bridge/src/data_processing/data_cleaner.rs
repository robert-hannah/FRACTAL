// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::price::Price;

// Local


/// Responsibilities:
///     - Validate incoming message schema (e.g., price and timestamp are present and correct types).
///     - Filter out outliers using statistical thresholds (e.g., z-score or relative % change).
///     - Maintain internal clocks or use NTP to synchronize time.
///     - Use rolling buffers and reconnection logic to ensure continuity.
///     - Handle reconnections with snapshot-and-diff style recovery, if supported by the exchange.
pub struct DataCleaner {
    pub last_update: Price,
}
