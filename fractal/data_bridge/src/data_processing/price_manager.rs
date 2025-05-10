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
use crate::data_processing::data_cleaner::DataCleaner;
use crate::data_processing::price_history::PriceHistory;
use crate::data_processing::feature_registry_provider::FeatureRegistryProvider;
use crate::data_processing::price_registry_provider::PriceRegistryProvider;


/// Responsibilities:
///      - Clean data
///      - Send to price history
///      - Generate price series
///      - Generate features
pub struct PriceManager {
    pub data_cleaner: DataCleaner,
    pub price_histories: [PriceHistory; Timescale::SIZE],
    pub price_registry_provider: PriceRegistryProvider,
    pub feature_registry_provider: FeatureRegistryProvider
}

impl PriceManager {
    pub fn new() -> Self {
        PriceManager {
            data_cleaner: DataCleaner::new(),
            price_histories: Timescale::ALL.map(|ts| PriceHistory::new(ts)),
            price_registry_provider: PriceRegistryProvider::new(),
            feature_registry_provider: FeatureRegistryProvider::new()
        }
    }

    pub fn handle_price_update(&mut self, price: Price) {
        // OK - TODO: 
        // Build data cleaner, I don't thikn this needs to know about candles, just does this fit in the data set
        // I think one invalid candle is enough to invalidate the whole history, don't need to worry about smoothing data... or trying to correct right?
        // We can discard it and move on, history set to invalid when a candle timestamp is missed! 
        // Yes perfect, that way only the smallest timescale is affected first, shoudl buff out quickly depending how long the error prolongs for

        // Update price history accordingly. Need to figure out if we calc candle time here or not?
        // Nah do it in history, easier to manage and less calcualtions, tidier
        // 

        // Bunch of if statements to check if we can calc prices and feature registries

        // Return an optional if possible? Probs another enum lol

        // Bosh

        // Clean the data
        // Only do cleaning on M1 scale as validity will propagte upwards
        let (candle_valid, candle) = self.data_cleaner.clean_data(price, self.price_histories[Timescale::M1.to_index()].get_last_prices(10));

        // Send to all price histories
        self.price_histories[Timescale::M1.to_index()].add_price(price);

        // Generate price series
        self.price_registry_provider.generate_price_registry();

        // Generate features
        self.feature_registry_provider.generate_feature_registry();
    }
}
