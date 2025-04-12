// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use hyperion_framework::messages::container_directive::ContainerDirective;
use hyperion_framework::messages::component_directive::ComponentDirective;
use hyperion_framework::containerisation::traits::HyperionContainerDirectiveMessage;

use serde::{Serialize, Deserialize};

// Local
use crate::messages::price_series_registry::PriceSeriesRegistry;
use crate::messages::feature_set_registry::FeatureSetRegistry;

// This will be the message that is sent between containers
// Container and componnet directives are essential for the Hyperion Network
// The rest are FRACTAL specific


#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ContainerMessage {
    ContainerDirectiveMsg       (ContainerDirective),
    ComponentDirectiveMsg       (ComponentDirective),
    PriceSeriesRegistryMsg      (PriceSeriesRegistry),
    FeatureSetRegistryMsg       (FeatureSetRegistry),
    // Add more messages as needed
}

impl HyperionContainerDirectiveMessage for ContainerMessage {
    // Gets ContainerDirective if is instance
    fn get_container_directive_message(&self) -> Option<&ContainerDirective> {
        if let ContainerMessage::ContainerDirectiveMsg(directive) = self {
            Some(directive)
        } else {
            None
        }
    }
}
