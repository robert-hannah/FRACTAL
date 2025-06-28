# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard
from typing import Any

# Package
import numpy as np

# Local
from src.internal_types.candle import Candle
from src.internal_types.trade import Trade
from src.internal_types.direction import Direction
from src.internal_types.fee_type import FeeType


class TradingDesk:
    """
    Responsibilities:
    - Accept trades
    - Automatically close trades which hit TP/SL
    - Return trade results in terms of P/L
    - Simulate slippage based off current price momentum
    - Simulate market latency
    - Simulate order books
    - Simulate transaction costs
    """

    def __init__(self, config: dict[str, Any], candles_1m: dict[np.uint64, Candle]):
        self.candles_1m: dict[np.uint64, Candle] = candles_1m
        config = config['environment_1_config']['trading_desk']
        self.maker_fee                      = float(config['maker_fee'])
        self.taker_fee                      = float(config['taker_fee'])
        self.max_spread_percentage          = float(config['max_spread_percentage'])
        self.max_latency_offset_percentage  = float(config['max_latency_offset_percentage'])
        self.max_slippage_percentage        = float(config['max_slippage_percentage'])

    def run_trade(self, new_trade: Trade) -> float:
        """
        Takes a trade and runs it through the market simulator.
        Returns profit in USD
        Conditions:
        - Assumes all trades are taker
        """
        # Simulate trade entry fee
        new_trade.add_fee_to_trade(key=FeeType.Entry, fee_percentage=self.taker_fee)

        # Simulate trade entry price
        target_price = new_trade.get_target_entry_price()
        actual_price = self._calculate_order_latency_offset(target_price)
        actual_price = self._calculate_spread_offset(actual_price, new_trade.get_direction())
        actual_price = self._calculate_slippage_offset(actual_price, new_trade.get_direction())
        new_trade.set_actual_entry_price(actual_price)

        # Iterate through 1m candles to find where the trade goes (take profit/stop loss)
        timestamps = sorted(self.candles_1m.keys())
        candle_time_index = timestamps.index(new_trade.get_trade_timestamp_ms())
        while candle_time_index < len(timestamps):
            candle: Candle = self.candles_1m[timestamps[candle_time_index]]
            trade_closing_price = self._check_trade_progress(new_trade, candle)
            if trade_closing_price is not None:
                break
            candle_time_index += 1
        else:
            # Trade never closed. This may need to be fixed at some point...
            raise RuntimeError(f"Trade never closed after open at {new_trade.get_trade_timestamp_ms()} - ran out of data")

        # Simulate trade exit fee
        new_trade.add_fee_to_trade(key=FeeType.Exit, fee_percentage=self.taker_fee)

        return new_trade.calculate_trade_profit(trade_closing_price)

    def _calculate_slippage_offset(self, price: float, direction: Direction) -> float:
        """
        Applies price slippage that occurs due to market impact or poor liquidity
        Direction affects whether slippage pushes price against the trader:
            - Long trades get a higher price
            - Short trades get a lower price
        Shortcomings:
            - Based on normal gaussian distribution rather than simulating an order book
        """
        sigma = self.max_slippage_percentage / 3  # 3 sigma, 99.7% of points will fall within bounds
        slippage_adjustment = abs(np.random.normal(0.0, sigma))
        offset_multiplier = 1 + slippage_adjustment if direction == Direction.Long else 1 - slippage_adjustment
        return price * offset_multiplier

    def _calculate_spread_offset(self, price: float, direction: Direction) -> float:
        """
        Simulates the bid/ask spread that affects execution price.
        Applies a fixed spread percentage to the base price depending on trade direction
            - Long pays the ask (price + spread)
            - Short pays the bid (price - spread)
        Shortcomings:
            - Spread is a constant offset rather than based on market volatility/momentum
        """
        offset_multiplier = 1 + self.max_spread_percentage if direction == Direction.Long else 1 - self.max_spread_percentage
        return price * offset_multiplier

    def _calculate_order_latency_offset(self, price: float) -> float:
        """
        Simulates price drift due to network or exchange latency between trade decision and execution
        Shortcomings:
            - Based on normal gaussian distribution for now
            - Assumes a price offset always occurs, even in flat conditions
        """
        sigma = self.max_latency_offset_percentage / 3  # 3 sigma, 99.7% of points will fall within bounds
        offset_multiplier = 1 + np.random.normal(0.0, sigma)
        return price * offset_multiplier

    @staticmethod
    def _check_trade_progress(trade: Trade, candle: Candle) -> float | None:
        sl = trade.get_stop_loss_value()
        tp = trade.get_take_profit_value()

        match trade.get_direction():
            case Direction.Long:
                tp_hit = candle.candle_open >= tp or candle.high >= tp or candle.close >= tp
                sl_hit = candle.candle_open <= sl or candle.low <= sl or candle.close <= sl
            case Direction.Short:
                tp_hit = candle.candle_open <= tp or candle.low <= tp or candle.close <= tp
                sl_hit = candle.candle_open >= sl or candle.high >= sl or candle.close >= sl
            case _:
                raise ValueError(f"Unrecognised trade direction at {trade.get_trade_timestamp_ms()}: "
                                 f"{trade.get_direction()}")

        # Check if the trade can be closed
        if tp_hit and sl_hit:
            # This is a complex scenario where both the TP and SL have been triggered in one candle...
            # Current method will be to choose whichever bound is closest to the candle's open price
            # Hopefully this will be a rare case and shouldn't affect training too much
            print(f"WARNING: Ambiguous TP/SL case at {trade.get_trade_timestamp_ms()}: Open={candle.candle_open}, "
                  f"TP={tp}, SL={sl}")
            sl_diff = abs(candle.candle_open - sl)
            tp_diff = abs(candle.candle_open - tp)
            return tp if tp_diff < sl_diff else sl
        elif tp_hit:
            # Simple win
            return tp
        elif sl_hit:
            # Simple lose
            return sl
        else:
            # Do nothing
            return None
