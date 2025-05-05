// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Standard

// Package
use fractal_common::messages::price::Price;

// Local
use crate::data_processing::data_cleaner::DataCleaner;
use crate::data_processing::price_history::PriceHistory;
use crate::data_processing::feature_registry_provider::FeatureRegistryProvider;
use crate::data_processing::price_registry_provider::PriceRegistryProvider;


/// Responsibilities:
///      - Clean data
///      - Send to price history
///      - Generate price series
///      - Generate features
pub struct PriceEntry {
    pub data_cleaner: DataCleaner,
    pub price_history: PriceHistory,
    pub price_registry_provider: PriceRegistryProvider,
    pub feature_provider: FeatureRegistryProvider
}

impl PriceEntry {
    // pub fn new() -> Self {
    //     PriceEntry {
    //         data_cleaner: DataCleaner::new(),
    //         price_history: PriceHistory::new(),
    //         price_registry_provider: PriceRegistryProvider::new(),
    //         feature_provider: FeatureRegistryProvider::new()
    //     }
    // }

    // pub fn handle_price_update(&mut self, price: Price) {
    //     // Clean the data
    //     self.data_cleaner.clean_data(price);

    //     // Send to price history
    //     self.price_history.add_price(price);

    //     // Generate price series
    //     self.price_registry_provider.generate_price_series();

    //     // Generate features
    //     self.feature_provider.generate_features();
    // }
}
