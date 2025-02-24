// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Deserialize, Serialize};
use hyperion_network::messages::container_directive::ContainerDirective as CD;

// Local
use crate::messages::price_carrier::PriceCarrier as PC;

// This will be the message that is sent between containers
// Container directive is essential for hyperion to work
// The rest are FRACTAL specific


#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ContainerMessage {
    ContainerDirectiveMsg       (CD),
    PriceCarrierMsg             (PC)
}
