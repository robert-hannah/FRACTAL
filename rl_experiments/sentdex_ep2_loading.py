

import gymnasium
from stable_baselines3 import PPO
import os
import time

ALGO_NAME = "PPO"

# So idea is to save the model regualrly, and then load it later
# This way you can continue training/use a model from a relatively high reward point if the model tanks at some point

model_path = f"models_dir/{ALGO_NAME}/{ALGO_NAME}_lunarlander_1500000.zip"
log_dir = "logs/" + ALGO_NAME

env = gymnasium.make("LunarLander-v3", render_mode="human")
env.reset()

# Load model this time!
model = PPO.load(model_path, env=env, device="cpu")

episodes = 10
for episode in range(episodes):
    observation, info = env.reset()
    done = False
    while not done:
        env.render()
        action, _ = model.predict(observation)
        observation, reward, done, truncated, info = env.step(action)

env.close()
