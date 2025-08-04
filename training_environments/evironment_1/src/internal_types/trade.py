# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard

# Package
import numpy as np

# Local
from src.internal_types.direction import Direction
from src.internal_types.fee_type import FeeType


class Trade:
    def __init__(self, timestamp_ms: np.uint64, direction: Direction, target_entry_price: float, take_profit: float, stop_loss: float,
                 price_normalisation_factor: float):
        self._timestamp_ms = timestamp_ms
        self._direction = direction
        self._target_entry_price = target_entry_price + price_normalisation_factor
        self._actual_entry_price = None
        self._trade_value_usd = 100.0
        self._take_profit = take_profit + price_normalisation_factor
        self._stop_loss = stop_loss + price_normalisation_factor
        self._fees_applied: dict[FeeType, float] = {}

    def get_trade_timestamp_ms(self) -> np.uint64:
        return self._timestamp_ms

    def get_direction(self) -> Direction:
        return self._direction

    def get_target_entry_price(self) -> float:
        return self._target_entry_price

    def set_actual_entry_price(self, price: float):
        self._actual_entry_price = price

    def get_take_profit_value(self) -> float:
        return self._take_profit

    def get_stop_loss_value(self) -> float:
        return self._stop_loss

    def add_fee_to_trade(self, key: FeeType, fee_percentage: float):
        self._fees_applied[key] = fee_percentage

    def calculate_trade_profit(self, exit_price: float) -> float:
        if self._actual_entry_price is None:
            raise ValueError("Actual entry price has not been set before profit calculation.")

        entry_fee = self._trade_value_usd * self._fees_applied[FeeType.Entry]
        value_multiplier = (exit_price / self._actual_entry_price) if self._direction == Direction.Long \
            else 1 + (1 - (exit_price / self._actual_entry_price))
        final_trade_value = value_multiplier * self._trade_value_usd
        exit_fee = final_trade_value * self._fees_applied[FeeType.Exit]

        return final_trade_value - self._trade_value_usd - entry_fee - exit_fee
