// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::price::Price;
use fractal_common::enums::timescale::Timescale;

// Local


/// Responsibilities:
///     - Generate price series registries from price history
pub struct PriceRegistryProvider {
    pub timescale: Timescale,
    pub price: Price
}
