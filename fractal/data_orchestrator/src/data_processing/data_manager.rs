// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
//
// Copyright 2026 Robert Hannah
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;
use std::sync::Arc as StdArc;

// Package
use fractal_common::enums::ticker::Ticker;
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::price::Price;
use fractal_common::messages::market_data_context::MarketDataContext;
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
    validation_history_size: usize,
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
                    config.component.price_data_validation.validate_continuous_history_all,
                    config.component.price_data_validation.validate_continuous_history_m1,
                )
            );
        }

        Self {
            data_validator: PriceValidator::new(
                config.component.price_data_validation.candle_continuity_enabled,
                config.component.price_data_validation.candle_continuity_tolerance_percentage,
                config.component.price_data_validation.modified_z_score_threshold,
                config.component.price_data_validation.outlier_detection_enabled,
                config.component.price_data_validation.candle_geometry_check_enabled,
                config.component.price_data_validation.min_history_size,
            ),
            validation_history_size: config.component.price_data_validation.validation_history_size,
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
    ) -> Option<MarketDataContext> {
        // Only does validation on M1 scale as validity will propagate upwards
        // Set validation flag on price
        price.set_is_valid(self.data_validator.validate(
            &price,
            self.price_histories.get(&Timescale::M1).unwrap().get_latest_prices(self.validation_history_size),
        ));

        if price.is_valid() {
            log::debug!(
                "DataOrchestrator validated price at {} for ticker BTCUSD",
                price.get_timestamp_ms()
            );

            // Update price histories with the new price
            for (_, history) in self.price_histories.iter_mut() {
                history.append_price(price.clone());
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

                // Generate MarketDataContext
                let mdc = MarketDataContext::new(
                    time_of_validity_ms,
                    self.price_registry_provider.generate_price_series_registry(
                        &all_prices, time_of_validity_ms
                    )?,
                    self.feature_registry_provider.generate_feature_set_registry(
                        &all_prices, time_of_validity_ms
                    )?
                );  

                Some(mdc)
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
