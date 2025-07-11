# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard

# Package

# Local


class DataCleaner:

    @staticmethod
    def remove_unwanted_price_values(config: dict, prices: list[dict]) -> list[dict]:
        """
        Removes keys from low level price data to keep data more concise
        """
        keys_to_remove: list[str] = list(*config['environment_1_config']['data_cleaning']['keys_to_remove_from_prices'].values())

        for price_registry in prices:                               # Cycling registries
            for price_series in price_registry['data'].values():    # Cycling timescales
                for price in price_series['prices']:                # Cycling prices within timescales
                    for key in keys_to_remove:                      # Now remove these keys from the price
                        del price[key]

        return prices

    @staticmethod
    def remove_last_entries(config: dict, prices: list[dict]) -> list[dict]:
        """
        Truncate the end of the dataset to ensure we don't hit invalid index in trading desk
        """
        entry_count_to_remove = int(config['environment_1_config']['data_cleaning']['truncate_data_by'])
        for _ in range(entry_count_to_remove):
            prices.pop()
        return prices
