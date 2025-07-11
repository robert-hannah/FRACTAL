# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard

# Package

# Local


import gym

env = gym.make("LunarLander-v2")

env.reset()

print("Sample action: ", env.action_space.sample())
print("Observation space shape: ", env.observation_space.shape)
print("Sample observation: ", env.observation_space.sample())

env.close()
