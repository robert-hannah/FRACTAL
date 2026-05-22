#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DATE=$(date +%Y%m%d)
RELEASE_NAME="FRACTAL_BacktestRelease_001_${DATE}"
RELEASE_DIR="${SCRIPT_DIR}/../releases/${RELEASE_NAME}"

# Verify python3.12 is available before starting the build
if ! command -v python3.12 &>/dev/null; then
    echo "Error: python3.12 not found in PATH" >&2
    exit 1
fi

echo "Building ${RELEASE_NAME}..."
echo "Python: $(python3.12 --version)"

cd "${SCRIPT_DIR}"
PYO3_PYTHON=python3.12 cargo build --release

mkdir -p "${RELEASE_DIR}"
cp "target/release/backtest_pipeline" "${RELEASE_DIR}/"
cp -r configuration/ "${RELEASE_DIR}/"
cp -r data/ "${RELEASE_DIR}/"

echo "Done: ${RELEASE_DIR}"
