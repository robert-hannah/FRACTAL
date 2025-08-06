# -----------------------------------------------------------------------------------------------------------------------
#  Future-Ready Autonomous Crypto Trading Agent Laboratory (FRACTAL) : ACT3
#  Agent Training Area: environment_1
#  Reuse of this software or any components within without prior permission is strictly prohibited.
#  Ⓒ 2025 Robert Hannah - All rights reserved.
# ----------------------------------------------------------------------------------------------------------------------

# Standard

# Package
import onnx
import onnxruntime as ort
import numpy as np

# Local


# Load ONNX model
model = onnx.load("../rl_trading_agent_0.onnx")
onnx.checker.check_model(model)

# Prepare dummy input (should match shape: [1, 33, 32])
dummy_input = np.random.randn(1, 33, 32).astype(np.float32)

# Run inference
ort_session = ort.InferenceSession("../rl_trading_agent_0.onnx")
outputs = ort_session.run(None, {"input": dummy_input})

print("ONNX output:", outputs)
