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
from src.internal_types.candle import Candle


class CandleExtractor:

    @staticmethod
    def extract_1m_candles(prices: dict) -> dict[np.uint64, Candle]:
        prices: list[dict] = prices['records']

        result: dict[np.uint64, Candle] = {}
        for price_registry in prices:                               # Cycling registries
            price_series_m1 = price_registry['data']['M1']
            latest_price = price_series_m1['prices'][0]
            result[np.uint64(price_series_m1['newest_candle_time_ms'])] = Candle(
                candle_open=latest_price['open'],
                high=latest_price['high'],
                low=latest_price['low'],
                close=latest_price['close'],
            )

        return result

    @staticmethod
    def remove_candle_data(self):
        # TODO: This for timestamp, volume etc?
        pass
