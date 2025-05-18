// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::sync::Arc as StdArc;

// Package
use fractal_common::messages::price::Price;
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;

// Local
use crate::config::Config;
use crate::data_processing::data_validator::DataValidator;
use crate::data_processing::price_history::PriceHistory;
use crate::data_processing::feature_registry_provider::FeatureRegistryProvider;
use crate::data_processing::price_registry_provider::PriceRegistryProvider;


/// Responsibilities:
/// Holds and drives all the classes which:
///      - Validate data
///      - Send to price history
///      - Generate price series
///      - Generate feature sets
#[derive(Clone, Debug)]
pub struct PriceManager {
    data_validator: DataValidator,
    price_histories: [PriceHistory; Timescale::SIZE],
    price_registry_provider: PriceRegistryProvider,
    feature_registry_provider: FeatureRegistryProvider
}

impl PriceManager {
    pub fn new(config: StdArc<Config>) -> Self {
        PriceManager {
            data_validator: DataValidator::new(
                config.component.data_validation.percentage_tolerance, 
                config.component.data_validation.modified_z_score_threshold,
                config.component.data_validation.min_history_size
            ),
            price_histories: Timescale::ALL.map(
                |ts| PriceHistory::new(ts)
            ),
            price_registry_provider: PriceRegistryProvider::new(
                config.clone()
            ),
            feature_registry_provider: FeatureRegistryProvider::new(
                config.clone()
            )
        }
    }

    pub fn handle_price_update(&mut self, mut price: Price) -> Option<(PriceSeriesRegistry, FeatureSetRegistry)> {
        // Only do validation on M1 scale as validity will propagte upwards
        // Set validation flag on price
        price.set_is_valid(self.data_validator.validate(&price, self.price_histories[Timescale::M1.to_index()].get_first_count_prices(10)));

        if price.is_valid() { 
            // Update price histories with the new price
            for history in self.price_histories.iter_mut() {
                history.handle_price_update(price.clone());
            }

            // TODO: Do for each timescale
            // Check if all histories are valid
            let all_histories_valid = self.price_histories.iter().all(|history| history.is_valid_history());

            if all_histories_valid {
                // If all histories are valid, generate registries
                let psr: PriceSeriesRegistry = self.price_registry_provider.generate_price_series_registry()?;
                let fsr: FeatureSetRegistry = self.feature_registry_provider.generate_feature_set_registry()?;
                Some((psr, fsr))
            } else {
                log::warn!("Price histories are not full, cannot generate registries");
                None
            }
        } else {
            log::warn!("Price update failed validation: {:?}", price);
            None
        }
        
    }
}
