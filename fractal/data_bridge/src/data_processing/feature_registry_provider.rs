// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard
use std::collections::HashMap;

// Package
use fractal_common::enums::feature_type::FeatureType;
use fractal_common::enums::ohlc::OHLC;
use fractal_common::enums::ticker::Ticker;
use fractal_common::enums::timescale::Timescale;
use fractal_common::messages::feature_set::FeatureSet;
use fractal_common::messages::feature_set_registry::FeatureSetRegistry;
use fractal_common::messages::price::Price;

// Local
// use crate::component::SERIES_LENGTH;
use crate::component::MAX_CANDLE_HISTORY;
use crate::config::Security;
use crate::features::ema::EMA;
use crate::features::feature::FeatureClone;
use crate::features::macd::MACD;
use crate::features::rsi::RSI;
use crate::features::sma::SMA;

/// Responsibilities:
///     - Generate feature set registries from price history
#[derive(Clone, Debug)]
pub struct FeatureRegistryProvider {
    ticker: Ticker,
    features: Vec<Box<dyn FeatureClone>>,
}

impl FeatureRegistryProvider {
    // This building correctly is vital to the function of this component, hence the panics everywhere
    // I don't want any missing values or parsing errors to go unnoticed as this could break everything
    pub fn new(ticker: Ticker, security: Security) -> Self {
        // Take feature information from config and initialise all features
        let mut features: Vec<Box<dyn FeatureClone>> = Vec::new();
        for config_timsescale in security.timescales.iter() {
            let ts = Timescale::from_string(&config_timsescale.name)
                .unwrap_or_else(|| panic!("Invalid timescale: {}", config_timsescale.name));

            for feature in config_timsescale.features.iter() {
                // Init feature
                let feature_type = FeatureType::from_string(&feature.name)
                    .unwrap_or_else(|| panic!("Invalid feature type: {}", feature.name));

                let feature_param_map: HashMap<&str, usize> = feature
                    .params
                    .iter()
                    .map(|param| (param.name.as_str(), param.value))
                    .collect();

                let feature: Box<dyn FeatureClone> =
                    Self::build_feature(feature_type, ts, feature_param_map, &feature.name);

                features.push(feature);
            }
        }
        Self { ticker, features }
    }

    fn build_feature(
        feature_type: FeatureType,
        ts: Timescale,
        feature_param_map: HashMap<&str, usize>,
        feature_name: &str,
    ) -> Box<dyn FeatureClone> {
        match feature_type {
            FeatureType::SMA => Box::new(SMA::new(
                ts,
                *feature_param_map
                    .get("period")
                    .unwrap_or_else(|| panic!("Missing 'period' for feature '{}'", feature_name)),
            )),
            FeatureType::EMA => Box::new(EMA::new(
                ts,
                *feature_param_map
                    .get("period")
                    .unwrap_or_else(|| panic!("Missing 'period' for feature '{}'", feature_name)),
            )),
            FeatureType::RSI => Box::new(RSI::new(
                ts,
                *feature_param_map
                    .get("period")
                    .unwrap_or_else(|| panic!("Missing 'period' for feature '{}'", feature_name)),
            )),
            FeatureType::MACD => Box::new(MACD::new(
                ts,
                *feature_param_map.get("fast_period").unwrap_or_else(|| {
                    panic!("Missing 'fast_period' for MACD feature '{}'", feature_name)
                }),
                *feature_param_map.get("slow_period").unwrap_or_else(|| {
                    panic!("Missing 'slow_period' for MACD feature '{}'", feature_name)
                }),
                *feature_param_map.get("signal_period").unwrap_or_else(|| {
                    panic!(
                        "Missing 'signal_period' for MACD feature '{}'",
                        feature_name
                    )
                }),
            )),
        }
    }

    /// Generate feature set registries from price history
    pub fn generate_feature_set_registry(
        &mut self,
        all_prices: HashMap<Timescale, [Price; MAX_CANDLE_HISTORY]>,
        time_of_validity_ms: u64,
    ) -> Option<FeatureSetRegistry> {
        // Extract close prices for each timescale
        let mut close_prices: HashMap<Timescale, [f32; MAX_CANDLE_HISTORY]> = HashMap::new();
        for (ts, prices) in all_prices.iter() {
            let close_prices_for_ts: [f32; MAX_CANDLE_HISTORY] = prices
                .iter()
                .map(|p| p.get(OHLC::Close))
                .collect::<Vec<f32>>()
                .try_into()
                .unwrap();
            close_prices.insert(*ts, close_prices_for_ts);
        }

        // Create map of FeatureSets
        let mut feature_sets: HashMap<Timescale, FeatureSet> = HashMap::new();

        // Calculate each feature and punt into a map of FeatureSets
        for feature in self.features.iter_mut() {
            let prices_for_feature = close_prices.get(&feature.get_timescale()).unwrap();
            match feature.calculate(prices_for_feature) {
                Ok(_) => {
                    if feature_sets.get(&feature.get_timescale()).is_none() {
                        feature_sets.insert(
                            feature.get_timescale(),
                            FeatureSet::new(feature.get_timescale()),
                        );
                    }
                    // Feature calculated successfully, add to feature set
                    feature_sets
                        .get_mut(&feature.get_timescale())
                        .unwrap()
                        .add_feature(feature.get_name(), feature.get_feature_map());
                }
                Err(e) => {
                    // Handle error
                    log::error!("Error calculating feature {}: {}", feature.get_name(), e);
                    return None;
                }
            }
        }

        // Create and return FeatureSetRegistry
        // log::info!("FeatureRegistryProvider: Generated feature set registry for ticker: {}, {} features calculated!", self.ticker.to_string(), feature_sets.len());
        // log::warn!("FeatureRegistryProvider: FeatureSetRegistry is {} KB in size!",
        //               std::mem::size_of_val(FeatureSetRegistry::new(self.ticker.clone(), true, time_of_validity_ms, feature_sets)) as f64 / 1024.0);
        //            Note: This was about 0.08KB last time I checked! ...this might be wrong actually. Either way, this is about 1/5 of the size of a PriceSeriesRegistry
        Some(FeatureSetRegistry::new(
            self.ticker.clone(),
            true,
            time_of_validity_ms,
            feature_sets,
        ))
    }
}
