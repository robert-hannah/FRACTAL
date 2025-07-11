

import gymnasium
from stable_baselines3 import PPO


env = gymnasium.make("LunarLander-v3", render_mode="human")
env.reset()

# Multi-layer perceptron policy - this doesn't ever really need to change
model = PPO("MlpPolicy", env, verbose=1, device="cpu")
model.learn(total_timesteps=10_000)

print(f"Using device: {model.device}")


epsiodes = 10

for episode in range(epsiodes):
    observation, info = env.reset()
    done = False
    while not done:
        env.render()
        # action, _states = model.predict(observation)
        observation, reward, done, truncated, info = env.step(env.action_space.sample())

env.close()
