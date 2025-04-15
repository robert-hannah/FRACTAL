// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Package
use serde::{Serialize, Deserialize};

use crate::enums::ohlc::OHLC;
// Local
use crate::enums::timescale::Timescale;
use crate::features::traits::Feature;
use crate::features::{
    sma::SMA,
    ema::EMA,
    macd::MACD,
    bollinger_bands::BollingerBands
};
use crate::messages::price_series::PriceSeries;


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeatureSet {
    pub timescale:  Timescale,
    pub sma: SMA,
    pub ema: EMA,
    pub macd: MACD,
    pub bollinger_bands: BollingerBands
}

impl FeatureSet {
    pub fn new(timescale: Timescale) -> Self {
        // Create a new FeatureSet with the given price series
        let sma = SMA::new(16);
        let ema = EMA::new(16);
        let macd = MACD::new();
        let bollinger_bands = BollingerBands::new(16, 0.1);

        Self {
            timescale,
            sma,
            ema,
            macd,
            bollinger_bands
        }
    }

    pub fn calculate(&mut self, price_series: PriceSeries) {
        // Calculate the features based on the new price series
        let closes = price_series.get_price_type(OHLC::Close);
        self.sma.calculate(&closes);
        self.ema.calculate(&closes);
        self.macd.calculate(&closes);
        self.bollinger_bands.calculate(&closes);
    }
}
