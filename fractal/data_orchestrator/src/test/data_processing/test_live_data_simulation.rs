// claude --resume 287f43d1-b995-4b99-a9bc-4cc683a42667

// -----------------------------------------------------------------------------------------------------------------
// Framework for Real-time Autonomous Crypto Trading and Adaptive Learning (FRACTAL) - ACT3
// Reuse of this software or any components within without prior permission is strictly prohibited.
// Ⓒ 2026 Robert Hannah - All rights reserved.
// -----------------------------------------------------------------------------------------------------------------

// Live data simulation tests for DataOrchestrator.
//
// BacktestEngine feeds clean, ordered, sequential M1 candles from CSV. A live Kraken websocket
// does none of that. These tests define the *correct* behaviour DO must exhibit when the data
// stream is imperfect, and are written TDD-style: tests in Category A and B are expected to fail
// against the current codebase because the required guards do not yet exist.

#[cfg(test)]
mod tests {
    use crate::component::MAX_CANDLE_HISTORY;
    use crate::data_processing::price_history::PriceHistory;
    use crate::data_processing::price_validator::PriceValidator;
    use fractal_common::enums::ohlc::OHLC;
    use fractal_common::enums::timescale::Timescale;
    use fractal_common::messages::price::Price;

    // ------------------------------------------------------------------
    // Helpers
    // ------------------------------------------------------------------

    const M1_STEP_MS: u64 = 60_000;
    // Timestamps: ts(0)=60_000, ts(1)=120_000, ts(n) = (n+1)*60_000
    fn ts(n: u64) -> u64 { M1_STEP_MS + n * M1_STEP_MS }

    fn make_price(timestamp_ms: u64, open: f32, close: f32, high: f32, low: f32, volume: f32) -> Price {
        Price::new(timestamp_ms, open, close, high, low, volume, 0)
    }

    fn make_valid_price(timestamp_ms: u64) -> Price {
        let mut p = make_price(timestamp_ms, 100.0, 101.0, 102.0, 99.0, 10.0);
        p.set_is_valid(true);
        p
    }

    // Pushes `count` sequential valid M1 candles starting at ts(start_n).
    fn fill(history: &mut PriceHistory, count: usize, start_n: u64) {
        for i in 0..count {
            history.append_price(make_valid_price(ts(start_n + i as u64)));
        }
    }

    // Returns a history already filled with MAX_CANDLE_HISTORY sequential valid candles.
    fn filled_history() -> PriceHistory {
        let mut h = PriceHistory::new(Timescale::M1, true, true);
        fill(&mut h, MAX_CANDLE_HISTORY, 0);
        h
    }

    // Validator with geometry check enabled, continuity and outlier detection off.
    fn default_validator() -> PriceValidator {
        PriceValidator::new(false, 1.0, 3.0, false, true, 3)
    }


    // ==================================================================
    // CATEGORY A — Stale / out-of-order candle handling
    //
    // On a live websocket, network reordering and duplicate delivery mean
    // candles can arrive with timestamps older than the current newest candle.
    // These must be silently discarded. Currently PriceHistory has no such
    // guard: it compares only `current_candle_time != incoming_timestamp`,
    // sees a new value, and pushes the stale candle to the front — regressing
    // current_candle_time and silently corrupting sort order.
    //
    // All three tests in this category are EXPECTED TO FAIL against the
    // current implementation.
    // ==================================================================

    /// A candle whose timestamp is behind the current newest must be discarded.
    /// After discarding, the front of the history must remain the newest candle.
    ///
    /// EXPECTED TO FAIL — no stale-candle guard exists in append_price.
    #[test]
    fn test_stale_candle_is_dropped() {
        let mut history = filled_history();
        let newest_ts = ts(MAX_CANDLE_HISTORY as u64 - 1);
        assert_eq!(history.get_all_prices().unwrap()[0].get_timestamp_ms(), newest_ts);

        // A candle timestamped well behind the current front
        let stale_ts = ts(MAX_CANDLE_HISTORY as u64 / 2);
        history.append_price(make_valid_price(stale_ts));

        assert_eq!(
            history.get_all_prices().unwrap()[0].get_timestamp_ms(),
            newest_ts,
            "Stale candle was pushed to front; it should have been dropped"
        );
    }

    /// After a stale candle is (incorrectly) accepted, current_candle_time regresses
    /// to the stale value. The next legitimate new candle then also pushes to front,
    /// leaving the stale candle stranded at index [1] between newer candles on either
    /// side — permanently breaking continuity.
    ///
    /// EXPECTED TO FAIL — corollary of the above.
    #[test]
    fn test_stale_candle_does_not_poison_subsequent_candles() {
        let mut history = filled_history();

        let stale_ts = ts(MAX_CANDLE_HISTORY as u64 / 2);
        history.append_price(make_valid_price(stale_ts));

        // The next legitimate candle, one step ahead of the true current newest
        let next_ts = ts(MAX_CANDLE_HISTORY as u64);
        history.append_price(make_valid_price(next_ts));

        assert_eq!(
            history.get_all_prices().unwrap()[0].get_timestamp_ms(),
            next_ts,
        );
        assert_eq!(
            history.get_all_prices().unwrap()[1].get_timestamp_ms(),
            ts(MAX_CANDLE_HISTORY as u64 - 1),
            "The stale candle must not appear at [1]; it should have been discarded before poisoning the sequence"
        );
    }

    /// A stale candle that is correctly discarded must not invalidate history.
    ///
    /// EXPECTED TO FAIL — if the stale candle is accepted (current bug), it breaks
    /// timestamp continuity and is_valid_history returns false.
    #[test]
    fn test_is_valid_history_survives_stale_candle() {
        let mut history = filled_history();
        assert!(history.is_valid_history());

        let stale_ts = ts(MAX_CANDLE_HISTORY as u64 / 2);
        history.append_price(make_valid_price(stale_ts));

        assert!(
            history.is_valid_history(),
            "is_valid_history returned false after a stale candle that should have been discarded"
        );
    }


    // ==================================================================
    // CATEGORY B — Reconnection burst
    //
    // Kraken's OHLC websocket subscription sends up to 720 historical candles
    // immediately after (re)connect. All of these will have timestamps older
    // than anything DO already holds. Without a stale-candle guard, every single
    // one gets pushed to the front — the VecDeque is destroyed.
    //
    // Both tests are EXPECTED TO FAIL against the current implementation.
    // ==================================================================

    /// After a reconnect, Kraken sends hundreds of old candles. None of them
    /// should be accepted; the front of the history must remain unchanged.
    ///
    /// EXPECTED TO FAIL — no stale-candle guard exists.
    #[test]
    fn test_reconnect_burst_does_not_corrupt_history() {
        let mut history = filled_history();
        let expected_front_ts = ts(MAX_CANDLE_HISTORY as u64 - 1);

        // Simulate Kraken sending 720 historical candles on reconnect — all older
        for i in 0..720u64 {
            history.append_price(make_valid_price(ts(i)));
        }

        assert_eq!(
            history.get_all_prices().unwrap()[0].get_timestamp_ms(),
            expected_front_ts,
            "Reconnect burst of old candles corrupted the front of history"
        );
        assert!(
            history.is_valid_history(),
            "is_valid_history must remain true after a reconnect burst of old candles"
        );
    }

    /// The reconnect burst must not push history beyond MAX_CANDLE_HISTORY.
    ///
    /// EXPECTED TO FAIL — without a guard, every old candle is pushed and then
    /// one is popped, but the VecDeque will stay at 250 only by accident.
    #[test]
    fn test_reconnect_burst_does_not_grow_history_beyond_max() {
        let mut history = filled_history();

        for i in 0..720u64 {
            history.append_price(make_valid_price(ts(i)));
        }

        assert_eq!(
            history.get_all_prices().unwrap().len(),
            MAX_CANDLE_HISTORY,
        );
    }


    // ==================================================================
    // CATEGORY C — Gap handling and recovery
    //
    // A gap arises when a candle arrives whose timestamp skips at least one
    // expected interval (e.g., a dropped candle, a brief exchange outage, or a
    // low-volume period with no trades). DO must correctly detect the gap and
    // refuse to emit MDC; it must then recover naturally once the gapped candle
    // has aged off the back of the history window.
    //
    // These tests confirm existing behaviour (should PASS) and define the
    // expected recovery path.
    // ==================================================================

    /// A single skipped candle must immediately invalidate history.
    #[test]
    fn test_single_gap_invalidates_history() {
        let mut history = filled_history();
        assert!(history.is_valid_history());

        // Skip ts(MAX_CANDLE_HISTORY); jump straight to ts(MAX_CANDLE_HISTORY + 1)
        let gap_ts = ts(MAX_CANDLE_HISTORY as u64 + 1);
        history.append_price(make_valid_price(gap_ts));

        assert!(!history.is_valid_history(), "A gap must invalidate history");
    }

    /// A gap must not self-heal just because more sequential candles arrive.
    /// It remains invalid as long as the gapped candle is still within the window.
    #[test]
    fn test_gap_does_not_self_heal_before_enough_candles() {
        let mut history = filled_history();

        let gap_ts = ts(MAX_CANDLE_HISTORY as u64 + 1);
        history.append_price(make_valid_price(gap_ts));

        // Feed 100 sequential candles — not enough to push the gap off the back (need 249)
        for i in 0..100u64 {
            history.append_price(make_valid_price(gap_ts + (i + 1) * M1_STEP_MS));
        }

        assert!(
            !history.is_valid_history(),
            "History must remain invalid while the gap is still within the 250-candle window"
        );
    }

    /// Once exactly MAX_CANDLE_HISTORY - 1 sequential candles have been fed after the
    /// gap, the gapped candle falls off the back and the history becomes valid again.
    #[test]
    fn test_gap_recovers_after_enough_fresh_candles() {
        let mut history = filled_history();

        let gap_ts = ts(MAX_CANDLE_HISTORY as u64 + 1);
        history.append_price(make_valid_price(gap_ts));
        assert!(!history.is_valid_history());

        // Feed exactly MAX_CANDLE_HISTORY - 1 more candles to push the gap off the back
        for i in 0..(MAX_CANDLE_HISTORY as u64 - 1) {
            history.append_price(make_valid_price(gap_ts + (i + 1) * M1_STEP_MS));
        }

        assert!(
            history.is_valid_history(),
            "History should recover validity once the gapped candle has aged off the back"
        );
    }

    /// After recovery, one more gap must re-invalidate history immediately.
    /// Recovery does not make DO immune to future gaps.
    #[test]
    fn test_recovered_history_is_invalidated_by_a_new_gap() {
        let mut history = filled_history();

        // Introduce and recover from first gap
        let gap1_ts = ts(MAX_CANDLE_HISTORY as u64 + 1);
        history.append_price(make_valid_price(gap1_ts));
        for i in 0..(MAX_CANDLE_HISTORY as u64 - 1) {
            history.append_price(make_valid_price(gap1_ts + (i + 1) * M1_STEP_MS));
        }
        assert!(history.is_valid_history(), "pre-condition: history recovered from gap1");

        // Introduce second gap
        let resume_ts = gap1_ts + MAX_CANDLE_HISTORY as u64 * M1_STEP_MS;
        let gap2_ts = resume_ts + 2 * M1_STEP_MS; // skip one step
        history.append_price(make_valid_price(gap2_ts));

        assert!(
            !history.is_valid_history(),
            "A second gap must re-invalidate history immediately"
        );
    }


    // ==================================================================
    // CATEGORY D — Forming candle (rapid same-timestamp updates)
    //
    // Kraken's OHLC websocket sends incremental updates to the current
    // (still-forming) candle as trades execute. DO receives many Price
    // messages sharing the same timestamp before that candle closes.
    // PriceHistory already has the update path; these tests verify the
    // OHLC accumulation rules are correct and stable under high churn.
    //
    // All tests in this category are EXPECTED TO PASS.
    // ==================================================================

    /// The open price is set on first arrival and must not be overwritten
    /// by subsequent updates to the same candle.
    #[test]
    fn test_forming_candle_open_is_immutable() {
        let mut history = PriceHistory::new(Timescale::M1, false, false);
        let t = ts(1);

        history.append_price(make_price(t, 100.0, 101.0, 102.0, 99.0, 1.0));
        history.append_price(make_price(t, 110.0, 105.0, 115.0, 95.0, 1.0)); // open=110, must be ignored

        assert_eq!(
            history.get_latest_prices(1)[0].get(OHLC::Open),
            100.0,
            "Open must not be overwritten by a same-timestamp update"
        );
    }

    /// High must be the maximum of all highs seen across same-timestamp updates.
    #[test]
    fn test_forming_candle_high_tracks_highest() {
        let mut history = PriceHistory::new(Timescale::M1, false, false);
        let t = ts(1);

        let highs = [102.0_f32, 115.0, 108.0, 120.0, 111.0];
        for &high in &highs {
            history.append_price(make_price(t, 100.0, 101.0, high, 95.0, 1.0));
        }

        assert_eq!(
            history.get_latest_prices(1)[0].get(OHLC::High),
            120.0,
            "High must be the running maximum across all same-timestamp updates"
        );
    }

    /// Low must be the minimum of all lows seen across same-timestamp updates.
    #[test]
    fn test_forming_candle_low_tracks_lowest() {
        let mut history = PriceHistory::new(Timescale::M1, false, false);
        let t = ts(1);

        let lows = [99.0_f32, 85.0, 92.0, 80.0, 95.0];
        for &low in &lows {
            history.append_price(make_price(t, 100.0, 101.0, 105.0, low, 1.0));
        }

        assert_eq!(
            history.get_latest_prices(1)[0].get(OHLC::Low),
            80.0,
            "Low must be the running minimum across all same-timestamp updates"
        );
    }

    /// Close must reflect the most recently received update for the candle.
    #[test]
    fn test_forming_candle_close_is_last_received() {
        let mut history = PriceHistory::new(Timescale::M1, false, false);
        let t = ts(1);

        history.append_price(make_price(t, 100.0, 101.0, 105.0, 95.0, 1.0));
        history.append_price(make_price(t, 100.0, 103.0, 105.0, 95.0, 1.0));
        history.append_price(make_price(t, 100.0, 99.5,  105.0, 95.0, 1.0));

        assert_eq!(
            history.get_latest_prices(1)[0].get(OHLC::Close),
            99.5,
            "Close must always reflect the value from the latest same-timestamp update"
        );
    }

    /// A burst of same-timestamp updates must not create multiple entries in history;
    /// all updates fold into the single forming candle at the front.
    #[test]
    fn test_rapid_forming_updates_do_not_grow_history() {
        let mut history = PriceHistory::new(Timescale::M1, false, false);
        let t = ts(1);

        for _ in 0..100 {
            history.append_price(make_price(t, 100.0, 101.0, 102.0, 99.0, 1.0));
        }

        assert_eq!(
            history.get_latest_prices(200).len(),
            1,
            "100 updates to the same candle must produce exactly one entry in history"
        );
    }

    /// After the forming candle closes (new timestamp arrives), the accumulated
    /// H/L/C of the forming candle must be preserved in history at index [1].
    #[test]
    fn test_forming_candle_values_preserved_after_close() {
        let mut history = PriceHistory::new(Timescale::M1, false, false);
        let t1 = ts(1);
        let t2 = ts(2);

        history.append_price(make_price(t1, 100.0, 101.0, 102.0, 99.0, 1.0));
        history.append_price(make_price(t1, 100.0, 104.0, 118.0, 88.0, 1.0)); // update
        history.append_price(make_price(t2, 104.0, 105.0, 106.0, 103.0, 1.0)); // new candle closes t1

        let prices = history.get_latest_prices(2);
        // t1 candle is now at [1]
        assert_eq!(prices[1].get(OHLC::Open),  100.0); // unchanged
        assert_eq!(prices[1].get(OHLC::High),  118.0); // max of 102, 118
        assert_eq!(prices[1].get(OHLC::Low),    88.0); // min of 99, 88
        assert_eq!(prices[1].get(OHLC::Close), 104.0); // last update's close
    }


    // ==================================================================
    // CATEGORY E — Flat and zero-volume candles (validator)
    //
    // In low-liquidity periods — late-night on alt pairs, exchange resets,
    // or the first candle of a new session — candles may be completely flat
    // (open=close=high=low) and/or have zero volume (no trades executed).
    // Both are valid exchange states that must pass through the pipeline.
    //
    // All tests in this category are EXPECTED TO PASS.
    // ==================================================================

    /// A flat candle (open=close=high=low) must pass the OHLC geometry check.
    /// high==low, high==open, high==close — all equality conditions are valid.
    #[test]
    fn test_flat_candle_passes_geometry_check() {
        let validator = default_validator();
        let flat = make_price(ts(1), 100.0, 100.0, 100.0, 100.0, 0.0);
        assert!(
            validator.check_ohlc_geometry(&flat),
            "A flat candle (open=close=high=low) must pass the geometry check"
        );
    }

    /// A flat candle with positive prices must pass the invalid-values check.
    #[test]
    fn test_flat_candle_passes_invalid_values_check() {
        let validator = default_validator();
        let flat = make_price(ts(1), 100.0, 100.0, 100.0, 100.0, 0.0);
        assert!(
            validator.check_for_invalid_values(&flat),
            "Flat candle with positive non-zero OHLC must pass the invalid-values check"
        );
    }

    /// Volume=0 means no trades executed in the period. This is a valid condition
    /// and must not cause the invalid-values check to reject the candle.
    /// (The check guards OHLC prices; volume legitimately can be zero.)
    #[test]
    fn test_zero_volume_passes_invalid_values_check() {
        let validator = default_validator();
        let p = make_price(ts(1), 100.0, 101.0, 102.0, 99.0, 0.0);
        assert!(
            validator.check_for_invalid_values(&p),
            "Volume=0 is a valid exchange condition and must not be rejected"
        );
    }

    /// A flat candle placed in a normal stream must pass full validation end-to-end.
    #[test]
    fn test_flat_candle_passes_full_validation_in_normal_stream() {
        let validator = default_validator();
        let past: Vec<Price> = (0..10)
            .map(|i| {
                let mut p = make_price(ts(i), 100.0, 100.5, 101.0, 99.5, 5.0);
                p.set_is_valid(true);
                p
            })
            .collect();

        let flat = make_price(ts(10), 100.0, 100.0, 100.0, 100.0, 0.0);
        assert!(
            validator.validate(&flat, past),
            "A flat candle in a normal price stream must pass full validation"
        );
    }

    /// When all past prices in the history are identical, the outlier detector's
    /// MAD is zero. The implementation must not panic and must pass the candle
    /// through (there is no meaningful baseline to detect against).
    #[test]
    fn test_all_identical_history_mad_zero_does_not_panic() {
        // Outlier detection explicitly ON for this test
        let validator = PriceValidator::new(false, 1.0, 3.0, true, false, 3);
        let past: Vec<Price> = (0..10)
            .map(|i| {
                let mut p = make_price(ts(i), 100.0, 100.0, 100.0, 100.0, 0.0);
                p.set_is_valid(true);
                p
            })
            .collect();

        // Any incoming price — even a large outlier — must not cause a panic
        let incoming = make_price(ts(10), 200.0, 200.0, 200.0, 200.0, 0.0);
        let result = validator.check_for_statistical_outliers(&incoming, past);
        // MAD=0 → no basis for outlier detection → must pass through as true
        assert!(result, "MAD=0 (identical history) must cause the outlier check to pass, not panic");
    }

    /// A doji candle (non-zero wick but open=close) must pass the geometry check.
    /// This is a common real-world candle shape — indecision / low momentum.
    #[test]
    fn test_doji_candle_passes_geometry_check() {
        let validator = default_validator();
        // open=close at mid-point, wick extends above and below
        let doji = make_price(ts(1), 100.0, 100.0, 105.0, 95.0, 3.0);
        assert!(
            validator.check_ohlc_geometry(&doji),
            "A doji candle (open=close, high!=low) must pass the geometry check"
        );
    }

    /// A high-volume flat candle (trades happened but price didn't move) must
    /// pass validation. Non-zero volume with all OHLC equal is a valid real state.
    #[test]
    fn test_flat_candle_with_nonzero_volume_passes_geometry() {
        let validator = default_validator();
        let p = make_price(ts(1), 50000.0, 50000.0, 50000.0, 50000.0, 999.0);
        assert!(validator.check_ohlc_geometry(&p));
        assert!(validator.check_for_invalid_values(&p));
    }
}
