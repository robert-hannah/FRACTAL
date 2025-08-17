// -----------------------------------------------------------------------------------------------------------------
// Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2025 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use crate::component::MAX_CANDLE_HISTORY;
    use crate::data_processing::price_history::PriceHistory;
    use fractal_common::enums::ohlc::OHLC;
    use fractal_common::enums::timescale::Timescale;
    use fractal_common::messages::price::Price;

    // Helper: create a dummy valid price with given timestamp and prices
    fn make_price(timestamp: u64, open: f32, close: f32, high: f32, low: f32) -> Price {
        Price::new(timestamp, open, close, high, low, 10., 0)
    }

    #[test]
    fn test_handle_price_update_new_candle_adds_to_front() {
        let mut ph = PriceHistory::new(Timescale::M1, true);

        // Insert a valid continuous sequence of valid candles
        for i in 0..MAX_CANDLE_HISTORY {
            let ts = 1_000_000 + i * 60_000;
            let mut p = make_price(ts as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            ph.handle_price_update(p);
        }

        let mut p1 = make_price(30_000_0000, 100.0, 101.0, 102.0, 99.0);
        ph.handle_price_update(p1.clone());

        p1.round_down_timestamp(Timescale::M1);
        assert_eq!(ph.get_all_prices().unwrap().len(), 250);
        assert_eq!(
            ph.get_all_prices().unwrap()[0].get_timestamp_ms(),
            p1.get_timestamp_ms()
        );

        // Adding a new candle with different timestamp pushes to front
        let mut p2 = make_price(40_000_000, 100.0, 101.0, 102.0, 99.0);
        ph.handle_price_update(p2.clone());

        p2.round_down_timestamp(Timescale::M1);
        assert_eq!(ph.get_all_prices().unwrap().len(), 250);
        assert_eq!(
            ph.get_all_prices().unwrap()[0].get_timestamp_ms(),
            p2.get_timestamp_ms()
        );
        assert_eq!(
            ph.get_all_prices().unwrap()[1].get_timestamp_ms(),
            p1.get_timestamp_ms()
        );
    }

    #[test]
    fn test_handle_price_update_same_candle_replaces_front() {
        let mut ph = PriceHistory::new(Timescale::M1, true);

        // Insert a valid continuous sequence of valid candles
        for i in 0..MAX_CANDLE_HISTORY {
            let ts = 1_000_000 + i * 60_000;
            let mut p = make_price(ts as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            ph.handle_price_update(p);
        }

        let p1 = make_price(30_000_000, 100.0, 101.0, 102.0, 99.0);
        ph.handle_price_update(p1.clone());

        // Update with same timestamp should replace front candle
        let p1_updated = make_price(30_000_000, 110.0, 101.0, 102.0, 99.0);
        ph.handle_price_update(p1_updated.clone());

        assert_eq!(ph.get_all_prices().unwrap().len(), 250);
        assert_eq!(ph.get_all_prices().unwrap()[0].get(OHLC::Open), 110.0);
    }

    #[test]
    fn test_handle_price_update_trims_history() {
        let mut ph = PriceHistory::new(Timescale::M1, true);

        for i in 0..(MAX_CANDLE_HISTORY + 10) {
            let ts = 1000 + i as u64 * 60000;
            let price = make_price(ts, 100.0, 101.0, 102.0, 99.0);
            ph.handle_price_update(price);
        }
        assert_eq!(ph.get_all_prices().unwrap().len(), MAX_CANDLE_HISTORY);
    }

    #[test]
    fn test_get_first_count_prices() {
        let mut ph = PriceHistory::new(Timescale::M1, true);

        for i in 0..5 {
            let ts = 1000 + i as u64 * 60000;
            let price = make_price(ts, 100.0, 101.0, 102.0, 99.0);
            ph.handle_price_update(price);
        }
        let first_3 = ph.get_first_count_prices(3);
        assert_eq!(first_3.len(), 3);
        let latest_ts =
            ((1000 + 4 * 60000) / Timescale::M1.as_secs() as u64) * Timescale::M1.as_secs() as u64;
        assert_eq!(first_3[0].get_timestamp_ms(), latest_ts); // newest first
    }

    #[test]
    fn test_is_valid_history_empty_returns_false() {
        let ph = PriceHistory::new(Timescale::M1, true);
        assert_eq!(ph.is_valid_history(), false);
    }

    #[test]
    fn test_is_valid_history_order_and_validity() {
        let mut ph = PriceHistory::new(Timescale::M1, true);
        let ts_base = 1_000_000;

        // Insert a valid continuous sequence
        for i in 0..MAX_CANDLE_HISTORY {
            let ts = ts_base + i * 60_000;
            let mut p = make_price(ts as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            ph.handle_price_update(p);
        }
        assert!(ph.is_valid_history());
    }

    #[test]
    fn test_valid_history_one_short() {
        let mut ph = PriceHistory::new(Timescale::M1, true);
        let ts_base = 1_000_000;

        // Insert a valid continuous sequence
        for i in 0..MAX_CANDLE_HISTORY - 1 {
            // one price short of valid history
            let ts = ts_base + i * 60_000;
            let mut p = make_price(ts as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            ph.handle_price_update(p);
        }
        assert!(!ph.is_valid_history());
    }

    #[test]
    fn test_invalid_history_for_validity() {
        let mut ph = PriceHistory::new(Timescale::M1, true);
        let ts_base = 1_000_000;

        // Insert a valid continuous sequence with invalid candles
        for i in 0..MAX_CANDLE_HISTORY {
            let ts = ts_base + i * 60_000;
            let mut p = make_price(ts as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(false);
            ph.handle_price_update(p);
        }
        assert!(!ph.is_valid_history());
    }

    #[test]
    fn test_invalid_history_for_order() {
        let mut ph = PriceHistory::new(Timescale::M1, true);
        let ts_base = 1_000_000;

        // Insert a valid continuous sequence
        for i in 0..MAX_CANDLE_HISTORY {
            let ts = ts_base + i * 60_000;
            let mut p = make_price(ts as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            ph.handle_price_update(p);
        }

        // Insert a candle with a timestamp gap
        let mut p_gap = make_price(
            (ts_base + (MAX_CANDLE_HISTORY * 60_000) + 60_000) as u64,
            100.0,
            101.0,
            102.0,
            99.0,
        ); // skipped a minute
        p_gap.set_is_valid(true);
        ph.handle_price_update(p_gap);
        assert!(!ph.is_valid_history());

        // Add another as if nothing happened...
        let mut p_resume = make_price(
            (ts_base + (MAX_CANDLE_HISTORY * 60_000) + 120_000) as u64,
            100.0,
            101.0,
            102.0,
            99.0,
        );
        p_resume.set_is_valid(true);
        ph.handle_price_update(p_resume);
        assert!(!ph.is_valid_history());
    }

    #[test]
    fn test_get_all_prices_returns_clone() {
        let mut ph = PriceHistory::new(Timescale::M1, true);

        // Insert a valid continuous sequence of valid candles
        for i in 0..MAX_CANDLE_HISTORY {
            let ts = 1_000_000 + i * 60_000;
            let mut p = make_price(ts as u64, 100.0, 101.0, 102.0, 99.0);
            p.set_is_valid(true);
            ph.handle_price_update(p);
        }

        let mut p1 = make_price(1000, 100.0, 101.0, 102.0, 99.0);
        ph.handle_price_update(p1.clone());

        let all_prices = ph.get_all_prices().unwrap();
        p1.round_down_timestamp(Timescale::M1);
        assert_eq!(all_prices.len(), 250);
        assert_eq!(all_prices[0].get_timestamp_ms(), p1.get_timestamp_ms());
    }
}
