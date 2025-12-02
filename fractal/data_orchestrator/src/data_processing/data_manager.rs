// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;
use std::sync::Arc as StdArc;

// Package
use fractal_common::enums::ticker::Ticker;
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::messages::price::Price;
use fractal_common::messages::price_series_registry::PriceSeriesRegistry;
use fractal_common::utilities::time_utilities;

// Local
use crate::component::MAX_CANDLE_HISTORY;
use crate::config::Config;
use crate::data_processing::feature_registry_provider::FeatureRegistryProvider;
use crate::data_processing::price_history::PriceHistory;
use crate::data_processing::price_registry_provider::PriceRegistryProvider;
use crate::data_processing::price_validator::PriceValidator;


/// Responsibilities:
/// Holds and drives all the classes which:
///      - Validate data
///      - Send to price history
///      - Generate price series
///      - Generate feature sets
#[derive(Debug)]
pub struct DataManager {
    data_validator: PriceValidator,
    price_histories: HashMap<Timescale, PriceHistory>,
    price_registry_provider: PriceRegistryProvider,
    feature_registry_provider: FeatureRegistryProvider,
}

impl DataManager {
    pub fn new(config: StdArc<Config>, ticker: Ticker) -> Self {
        // Generate price history map
        let mut price_histories = HashMap::new();
        for ts in Timescale::ALL.iter() {
            price_histories.insert(
                *ts,
                PriceHistory::new(
                    *ts,
                    config
                        .component
                        .price_data_validation
                        .validate_continuous_history,
                )
            );
        }

        Self {
            data_validator: PriceValidator::new(
                config.component.price_data_validation.percentage_tolerance,
                config
                    .component
                    .price_data_validation
                    .modified_z_score_threshold,
                config.component.price_data_validation.min_history_size,
            ),
            price_histories,
            price_registry_provider: PriceRegistryProvider::new(ticker.clone()),
            feature_registry_provider: FeatureRegistryProvider::new(
                ticker.clone(),
                config
                    .component
                    .input_data_directive
                    .securities
                    .iter()
                    .find(|s| s.ticker == ticker.to_string())
                    .expect("Ticker not found in securities")
                    .clone(),
            ),
        }
    }

    pub fn handle_price_update(
        &mut self,
        mut price: Price,
    ) -> Option<(PriceSeriesRegistry, FeatureSetRegistry)> {
        // Only does validation on M1 scale as validity will propagate upwards
        // Set validation flag on price
        price.set_is_valid(self.data_validator.validate(
            &price,
            self.price_histories.get(&Timescale::M1).unwrap().get_latest_prices(10),
        ));

        if price.is_valid() {
            log::debug!(
                "DataOrchestrator validated price at {} for ticker BTCUSD",
                price.get_timestamp_ms()
            );

            // Update price histories with the new price
            for (_, history) in self.price_histories.iter_mut() {
                history.handle_price_update(price.clone());
            }

            // Check if all histories are valid
            let all_histories_valid = self.price_histories
                .iter()
                .all(|(_, history)| history.is_valid_history());

            if all_histories_valid {
                // If all histories are valid, extract data and generate registries
                let all_prices: HashMap<Timescale, [Price; MAX_CANDLE_HISTORY]> = {
                    let mut all_prices = HashMap::new();
                    for ts in Timescale::ALL.iter() {
                        if let Some(prices) = self.price_histories.get(ts).unwrap().get_all_prices() {
                            all_prices.insert(*ts, prices);
                        } else {
                            log::warn!(
                                "Price history for timescale {:?} is empty",
                                ts
                            );
                            return None;
                        }
                    }
                    all_prices
                };

                // This could also be achieved like this, but it would be harder to debug - untested!
                // let all_prices: [[Price; MAX_CANDLE_HISTORY]; Timescale::SIZE] = self.price_histories
                //     .iter()
                //     .map(|h| h.get_all_prices())
                //     .collect::<Option<_>>()?;

                // Generate validity timestamp
                let time_of_validity_ms = time_utilities::get_current_epoch_time_ms();

                // Generate registries
                let psr: PriceSeriesRegistry = self
                    .price_registry_provider
                    .generate_price_series_registry(all_prices.clone(), time_of_validity_ms)?;
                let fsr: FeatureSetRegistry = self
                    .feature_registry_provider
                    .generate_feature_set_registry(all_prices.clone(), time_of_validity_ms)?;
                Some((psr, fsr))
            } else {
                log::warn!("Price histories are not complete, cannot generate registries");
                None
            }
        } else {
            log::warn!("Price update failed validation: {:?}", price);
            None
        }
    }
}
