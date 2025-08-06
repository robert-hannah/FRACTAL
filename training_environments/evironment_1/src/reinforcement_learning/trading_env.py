# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard
from typing import Any

# Package
import gymnasium as gym
import numpy as np
from gymnasium import spaces

# Local
from src.trading_desk.trading_desk import TradingDesk
from src.internal_types.trade import Trade
from src.internal_types.direction import Direction


class TradingEnv(gym.Env):
    """Custom Environment that follows gym interface."""

    metadata = {"render_modes": ["human"], "render_fps": 30}

    def __init__(self, price_data: list[dict[str, Any]], feature_data: list[dict[str, Any]], trading_desk: TradingDesk,
                 max_index: int):
        super().__init__()
        self.price_data = price_data
        self.feature_data = feature_data
        self.trading_desk = trading_desk
        self.current_index = 0
        self.max_index = max_index
        self.cash = 1000
        self.trade_count = 0
        self.loss_multiplier = 1.0
        self.win_multiplier = 50.0
        # Define action and observation space
        # They must be gym.spaces objects
        # Example when using discrete actions:
        self.action_space = spaces.Discrete(3)  # Hold/buy/sell
        # Example for using image as input (channel-first; channel-last also works):
        self.observation_space = spaces.Box(low=-np.inf, high=np.inf,
                                            shape=(33, 32), dtype=np.float32)  # See notes for why shape

    def step(self, action):
        reward = 0.0
        terminated = False
        truncated = False

        match action:
            case 0:  # Hold
                reward = -0.85
            case 1:  # Buy
                self.trade_count += 1
                trade = Trade(
                    timestamp_ms=self.price_data[self.current_index]["data"]["M1"]["prices"][0]["timestamp_ms"],
                    direction=Direction.Long,
                    target_entry_price=self.price_data[self.current_index]["data"]["M1"]["prices"][0]["close"],
                    take_profit=self.price_data[self.current_index]["data"]["M1"]["prices"][0]["close"] * 1.1,  # Just using 1% TP/SL for now
                    stop_loss=self.price_data[self.current_index]["data"]["M1"]["prices"][0]["close"] * 0.9,
                    price_normalisation_factor=self.price_data[self.current_index]["normalisation_factor"],
                )
                result_usd = self.trading_desk.run_trade(trade)
                # print(result_usd)
                reward = result_usd if result_usd > 0 else result_usd * self.loss_multiplier  # Just to emphasise that loss is bad

            case 2:  # Sell
                self.trade_count += 1
                trade = Trade(
                    timestamp_ms=self.price_data[self.current_index]["data"]["M1"]["prices"][0]["timestamp_ms"],
                    direction=Direction.Short,
                    target_entry_price=self.price_data[self.current_index]["data"]["M1"]["prices"][0]["close"],
                    take_profit=self.price_data[self.current_index]["data"]["M1"]["prices"][0]["close"] * 0.9,
                    stop_loss=self.price_data[self.current_index]["data"]["M1"]["prices"][0]["close"] * 1.1,
                    price_normalisation_factor=self.price_data[self.current_index]["normalisation_factor"],
                )
                result_usd = self.trading_desk.run_trade(trade)
                # print(result_usd)
                reward = result_usd * self.win_multiplier if result_usd > 0 else result_usd * self.loss_multiplier  # Just to emphasise that loss is bad

        self.cash += reward

        info = {
            "cash": self.cash,
            "current_index": self.current_index,
            "trades": self.trade_count,
            # "action": action,
            # "truncated": truncated,
            # "position": "long" if action == 1 else "short" if action == 2 else "flat"
        }

        if self.cash < 0:
            terminated = True
            print(f"\n\n{info}\n\n")

        if self.current_index == self.max_index:
            truncated = True
            print(f"\n\n{info}\n\n")
        else:
            self.current_index += 1
        observation = self.build_observation(self.current_index)

        return observation, reward, terminated, truncated, info

    def reset(self, seed=None, options=None):
        """
        This generates the starting point of a given episode (best if it's randomised)
        """
        # Hot garbage rn
        if options is None:
            options = {"max_starting_index": 1000}
        self.cash = 1000
        self.trade_count = 0
        start_point = np.random.randint(0, options["max_starting_index"])
        self.current_index = start_point
        observation = self.build_observation(start_point)
        info = {"start_point": start_point}
        return observation, info

    # def render(self):
    #     ...

    # def close(self):
    #     ...

    def build_observation(self, start_point: int = 0):
        return np.array([
            # M1
            [price["open"] for price in self.price_data[start_point]["data"]["M1"]["prices"]],
            [price["high"] for price in self.price_data[start_point]["data"]["M1"]["prices"]],
            [price["low"] for price in self.price_data[start_point]["data"]["M1"]["prices"]],
            [price["close"] for price in self.price_data[start_point]["data"]["M1"]["prices"]],
            self.feature_data[start_point]["data"]["M1"]["feature_map"]["MACD_12_26_9_M1"]["MACD"],
            self.feature_data[start_point]["data"]["M1"]["feature_map"]["MACD_12_26_9_M1"]["SIGNAL"],
            self.feature_data[start_point]["data"]["M1"]["feature_map"]["MACD_12_26_9_M1"]["HISTOGRAM"],
            # M5
            [price["open"] for price in self.price_data[start_point]["data"]["M5"]["prices"]],
            [price["high"] for price in self.price_data[start_point]["data"]["M5"]["prices"]],
            [price["low"] for price in self.price_data[start_point]["data"]["M5"]["prices"]],
            [price["close"] for price in self.price_data[start_point]["data"]["M5"]["prices"]],
            self.feature_data[start_point]["data"]["M5"]["feature_map"]["EMA_14_M5"]["EMA"],
            # M15
            [price["open"] for price in self.price_data[start_point]["data"]["M15"]["prices"]],
            [price["high"] for price in self.price_data[start_point]["data"]["M15"]["prices"]],
            [price["low"] for price in self.price_data[start_point]["data"]["M15"]["prices"]],
            [price["close"] for price in self.price_data[start_point]["data"]["M15"]["prices"]],
            self.feature_data[start_point]["data"]["M15"]["feature_map"]["EMA_12_M15"]["EMA"],
            # M30
            [price["open"] for price in self.price_data[start_point]["data"]["M30"]["prices"]],
            [price["high"] for price in self.price_data[start_point]["data"]["M30"]["prices"]],
            [price["low"] for price in self.price_data[start_point]["data"]["M30"]["prices"]],
            [price["close"] for price in self.price_data[start_point]["data"]["M30"]["prices"]],
            self.feature_data[start_point]["data"]["M30"]["feature_map"]["EMA_12_M30"]["EMA"],
            # H1
            [price["open"] for price in self.price_data[start_point]["data"]["H1"]["prices"]],
            [price["high"] for price in self.price_data[start_point]["data"]["H1"]["prices"]],
            [price["low"] for price in self.price_data[start_point]["data"]["H1"]["prices"]],
            [price["close"] for price in self.price_data[start_point]["data"]["H1"]["prices"]],
            self.feature_data[start_point]["data"]["H1"]["feature_map"]["EMA_12_H1"]["EMA"],
            # H4
            [price["open"] for price in self.price_data[start_point]["data"]["H4"]["prices"]],
            [price["high"] for price in self.price_data[start_point]["data"]["H4"]["prices"]],
            [price["low"] for price in self.price_data[start_point]["data"]["H4"]["prices"]],
            [price["close"] for price in self.price_data[start_point]["data"]["H4"]["prices"]],
            self.feature_data[start_point]["data"]["H4"]["feature_map"]["SMA_50_H4"]["SMA"],
            self.feature_data[start_point]["data"]["H4"]["feature_map"]["SMA_200_H4"]["SMA"],
        ])
