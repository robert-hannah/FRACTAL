// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};
use hyperion_network::messages::container_directive::ContainerDirective as ContD;
use hyperion_network::messages::component_directive::ComponentDirective as CompD;

// Local
use crate::messages::price_carrier::PriceCarrier as PC;

// This will be the message that is sent between containers
// Container directive is essential for hyperion to work
// The rest are FRACTAL specific


#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContainerMessage {
    ContainerDirectiveMsg       (ContD),
    ComponentDirectiveMsg       (CompD),
    PriceCarrierMsg             (PC)
}
