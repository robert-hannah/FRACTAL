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
        config = config['environment_1_config']['trading_desk']
        self.candles_1m                     = candles_1m
        self.maker_fee                      = float(config['maker_fee'])
        self.taker_fee                      = float(config['taker_fee'])
        self.max_spread_percentage          = float(config['max_spread_percentage'])
        self.max_latency_offset_percentage  = float(config['max_latency_offset_percentage'])
        self.max_slippage_percentage        = float(config['max_slippage_percentage'])

    def run_trade(self, new_trade: Trade) -> float:
        """
        Takes a trade and runs it through the market simulator. Returns P/L value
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
        #  TODO: Ok this is going to take some serious thought....  need to do long and short trades as well as thinking about SL/TP violations and OHLC :) GL
        # timestamps = sorted(self.candles_1m.keys())
        # candle_time_index = timestamps.index(new_trade.get_trade_timestamp_ms())
        # while trade_open := True:
        #     candle = self.candles_1m[timestamps[candle_time_index]]
        #     if candle.candle_open > new_trade.
        #     if 
            

        # Simulate trade exit fee
        new_trade.add_fee_to_trade(key=FeeType.Exit, fee_percentage=self.taker_fee)

        return new_trade.get_trade_result()

    # def find_trade_result(self):
    #     trade_open = True
    #     while trade_open:
    #         # bring in new candle
    #         # check sl/tp
    #         # if one triggered, find p/l
    #         # if both triggered:
    #         # - generate p/l based on which is closer to the open/close line
    #         # - generate p/l based on which cutoff is violated the most
    #         # - generate p/l based on if high is above TP but if close is below SL  (close will always happen last)
    #
    #
    #         trade_open = False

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
