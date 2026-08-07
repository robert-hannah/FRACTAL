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

#[cfg(test)]
mod tests {
    use crate::component::MAX_CANDLE_HISTORY;
    use crate::data_processing::price_history::PriceHistory;
    use fractal_common::enums::ohlc::OHLC;
    use fractal_common::enums::timescale::Timescale;
    use fractal_common::messages::price::Price;

    // Helper: create a dummy valid price with given timestamp and prices
    fn make_price(timestamp_ms: u64, open: f64, close: f64, high: f64, low: f64) -> Price {
        Price::new(timestamp_ms, open, close, high, low, 10., 0)
    }

    #[test]
    fn test_handle_price_update_new_candle_adds_to_front() {
        let mut price_history = PriceHistory::new(Timescale::M1, true, true);

        // Insert a valid continuous sequence of valid candles
        for i in 0..MAX_CANDLE_HISTORY {
            let timestamp_ms = 1_000_000 + i * 60_000;
            let mut p = make_price(timestamp_ms as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            price_history.append_price(p);
        }

        let mut p1 = make_price(30_000_000, 100.0, 101.0, 102.0, 99.0);
        price_history.append_price(p1.clone());

        p1.round_down_timestamp(Timescale::M1);
        assert_eq!(price_history.get_all_prices().unwrap().len(), 250);
        assert_eq!(
            price_history.get_all_prices().unwrap()[0].get_timestamp_ms(),
            p1.get_timestamp_ms()
        );

        // Adding a new candle with different timestamp pushes to front
        let mut p2 = make_price(40_000_000, 100.0, 101.0, 102.0, 99.0);
        price_history.append_price(p2.clone());

        p2.round_down_timestamp(Timescale::M1);
        assert_eq!(price_history.get_all_prices().unwrap().len(), 250);
        assert_eq!(
            price_history.get_all_prices().unwrap()[0].get_timestamp_ms(),
            p2.get_timestamp_ms()
        );
        assert_eq!(
            price_history.get_all_prices().unwrap()[1].get_timestamp_ms(),
            p1.get_timestamp_ms()
        );
    }

    #[test]
    fn test_handle_price_update_same_candle_replaces_front() {
        let mut price_history = PriceHistory::new(Timescale::M1, true, true);

        // Insert a valid continuous sequence of valid candles
        for i in 0..MAX_CANDLE_HISTORY {
            let timestamp = 1_000_000 + i * 60_000;
            let mut p = make_price(timestamp as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            price_history.append_price(p);
        }

        let p1 = make_price(30_000_000, 100.0, 101.0, 102.0, 99.0);
        price_history.append_price(p1.clone());

        // Update with same timestamp should replace relevant fields on latest candle
        let p1_updated = make_price(30_000_000, 110.0, 110.0, 110.0, 90.0);
        price_history.append_price(p1_updated.clone());

        assert_eq!(price_history.get_all_prices().unwrap()[0].get(OHLC::High), 110.0);      // Should replace
        assert_eq!(price_history.get_all_prices().unwrap()[0].get(OHLC::Low), 90.0);        // Should replace
        assert_eq!(price_history.get_all_prices().unwrap()[0].get(OHLC::Close), 110.0);     // Should replace
        assert_eq!(price_history.get_all_prices().unwrap()[0].get(OHLC::Open), 100.0);      // Should NOT replace

        // Update again but with data which shouldn't overwrite
        let p1_updated = make_price(30_000_000, 120.0, 105.0, 105.0, 92.0);
        price_history.append_price(p1_updated.clone());

        assert_eq!(price_history.get_all_prices().unwrap()[0].get(OHLC::High), 110.0);      // Should NOT replace
        assert_eq!(price_history.get_all_prices().unwrap()[0].get(OHLC::Low), 90.0);        // Should NOT replace
        assert_eq!(price_history.get_all_prices().unwrap()[0].get(OHLC::Close), 105.0);     // Should replace
        assert_eq!(price_history.get_all_prices().unwrap()[0].get(OHLC::Open), 100.0);      // Should NOT replace

        assert_eq!(price_history.get_all_prices().unwrap().len(), 250);
    }

    #[test]
    fn test_handle_price_update_trims_history() {
        let mut price_history = PriceHistory::new(Timescale::M1, true, true);

        for i in 0..(MAX_CANDLE_HISTORY + 10) {
            let timestamp_ms = 1_000_000 + i as u64 * 60_000;
            let price = make_price(timestamp_ms, 100.0, 101.0, 102.0, 99.0);
            price_history.append_price(price);
        }
        assert_eq!(price_history.get_all_prices().unwrap().len(), MAX_CANDLE_HISTORY);
    }

    #[test]
    fn test_get_first_count_prices() {
        let mut price_history = PriceHistory::new(Timescale::M1, true, true);

        for i in 0..5 {
            let timestamp = 1_000_000 + (i as u64 * 60_000);
            let price = make_price(timestamp, 100.0, 101.0, 102.0, 99.0);
            price_history.append_price(price);
        }
        let first_3 = price_history.get_latest_prices(3);
        assert_eq!(first_3.len(), 3);
        let factor_ms = Timescale::M1.as_secs() as u64 * 1000;
        let latest_timestamp_ms = ((1_000_000 + 4 * 60_000) / factor_ms) * factor_ms;
        assert_eq!(first_3[0].get_timestamp_ms(), latest_timestamp_ms); // newest first
    }

    #[test]
    fn test_is_valid_history_empty_returns_false() {
        let price_history = PriceHistory::new(Timescale::M1, true, true);
        assert_eq!(price_history.is_valid_history(), false);
    }

    #[test]
    fn test_is_valid_history_order_and_validity() {
        let mut price_history = PriceHistory::new(Timescale::M1, true, true);

        // Insert a valid continuous sequence
        for i in 0..MAX_CANDLE_HISTORY {
            let timestamp_ms = 1_000_000 + i * 60_000;
            let mut p = make_price(timestamp_ms as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            price_history.append_price(p);
        }
        assert!(price_history.is_valid_history());
    }

    #[test]
    fn test_valid_history_one_short() {
        let mut price_history = PriceHistory::new(Timescale::M1, true, true);

        // Insert a valid continuous sequence
        for i in 0..MAX_CANDLE_HISTORY - 1 {
            // one price short of valid history
            let timestamp_ms = 1_000_000 + i * 60_000;
            let mut p = make_price(timestamp_ms as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            price_history.append_price(p);
        }
        assert!(!price_history.is_valid_history());
    }

    #[test]
    fn test_invalid_history_for_validity() {
        let mut price_history = PriceHistory::new(Timescale::M1, true, true);

        // Insert a valid continuous sequence with invalid candles
        for i in 0..MAX_CANDLE_HISTORY {
            let timestamp_ms = 1_000_000 + i * 60_000;
            let mut p = make_price(timestamp_ms as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(false);
            price_history.append_price(p);
        }
        assert!(!price_history.is_valid_history());
    }

    #[test]
    fn test_invalid_history_for_order() {
        let mut price_history = PriceHistory::new(Timescale::M1, true, true);

        // Insert a valid continuous sequence
        for i in 0..MAX_CANDLE_HISTORY {
            let timestamp_ms = 1_000_000 + i * 60_000;
            let mut p = make_price(timestamp_ms as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            price_history.append_price(p);
        }

        // Insert a candle with a timestamp_ms gap
        let mut p_gap = make_price(
            (1_000_000 + (MAX_CANDLE_HISTORY * 60_000) + 60_000) as u64,
            100.0,
            101.0,
            102.0,
            99.0,
        ); // skipped a minute
        p_gap.set_is_valid(true);
        price_history.append_price(p_gap);
        assert!(!price_history.is_valid_history());

        // Add another as if nothing happened...
        let mut p_resume = make_price(
            (1_000_000 + (MAX_CANDLE_HISTORY * 60_000) + 120_000) as u64,
            100.0,
            101.0,
            102.0,
            99.0,
        );
        p_resume.set_is_valid(true);
        price_history.append_price(p_resume);
        assert!(!price_history.is_valid_history());
    }

    #[test]
    fn test_get_all_prices_returns_clone() {
        let mut price_history = PriceHistory::new(Timescale::M1, true, true);

        // Insert a valid continuous sequence of valid candles
        for i in 0..MAX_CANDLE_HISTORY {
            let timestamp_ms = 1_000_000 + i * 60_000;
            let mut p = make_price(timestamp_ms as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            price_history.append_price(p);
        }

        let mut p1 = make_price((1_000_000 + MAX_CANDLE_HISTORY * 60_000) as u64, 100.0, 101.0, 102.0, 99.0);
        price_history.append_price(p1.clone());

        let all_prices = price_history.get_all_prices().unwrap();
        p1.round_down_timestamp(Timescale::M1);
        assert_eq!(all_prices.len(), 250);
        assert_eq!(all_prices[0].get_timestamp_ms(), p1.get_timestamp_ms());
    }
}
