#-----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard
from typing import Any
from copy import deepcopy

# Package
import numpy as np

# Local


class ValueNormaliser:

    @staticmethod
    def normalise_prices_to_zero_upwards(prices: dict[str, Any], features: dict[str, Any]):
        """
        Finds the lowest price value for each snapshot and subtracts this value off every price value
        Finds the value from prices and then operates over both prices and features
        """
        print("\nNormalising data...")

        prices: list[dict] = prices['records']
        features: list[dict] = features['records']

        for index, price_registry in enumerate(prices):
            feature_registry = features[index]
            if price_registry['time_of_validity_ms'] != feature_registry['time_of_validity_ms']:
                raise ValueError(f"Price and Feature records are out of sync! @index_{index}")

            # Find the lowest price value across each timescale snapshot
            lowest_value = np.inf
            for price_series in price_registry['data'].values():    # Cycling timescales
                for price in price_series['prices']:                # Cycling prices within said timescale
                    if price['low'] < lowest_value:
                        lowest_value = deepcopy(price['low'])

            # Write the price offset value to the price registry to keep track of normalisation
            # Price and feature registries are what will be fed into the training algo as pairs
            price_registry['normalisation_factor'] = lowest_value

            # Now subtract this value across all price data points
            for price_series in price_registry['data'].values():    # Cycling timescales
                for price in price_series['prices']:                # Cycling prices within said timescales
                    price['open'] -= lowest_value
                    price['high'] -= lowest_value
                    price['low'] -= lowest_value
                    price['close'] -= lowest_value

            # And again for values within certain features
            for feature_set_timescale in feature_registry['data'].values():     # Cycling timescales
                for feature in feature_set_timescale['feature_map'].values():   # Cycling features within timescale
                    for specific_feature_name, values in feature.items():       # Cycling values for each feature
                        # We don't want to normalise MACD or RSI as they're just one a 0-100 scale
                        if any(key in specific_feature_name.upper() for key in ("SMA", "EMA")):
                            # Can't seem to modify lists in place for some reason...
                            feature[specific_feature_name] = [v - lowest_value for v in values]

        print("Data normalised successfully")
        return prices, features


    def remove_candle_data(self):
        # TODO: This for timestamp, volume etc?
        pass
