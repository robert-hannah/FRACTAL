#!/bin/bash

# ============================================================
#  FRACTAL Build & Launch Script (macOS)
# ============================================================

set -e

# ============================================================
#  BUILD PHASE
# ============================================================

packages=(
  "mission_control"
  "backtest_engine"
  "data_orchestrator"
  "signal_engine"
  "market_exposure_manager"
)

display_names=(
  "MissionControl"
  "BacktestEngine"
  "DataOrchestrator"
  "SignalEngine"
  "MarketExposureManager"
)

workspace_root="$(pwd)"
echo "Workspace root: $workspace_root"

# Build all packages
for package in "${packages[@]}"; do
  echo "🔨 Building $package..."
  cargo build --release -p "$package"
  echo "✅ $package built successfully."
done

echo "✅ All packages built successfully. Launching executables..."

# ============================================================
#  LAUNCH PHASE (Terminal.app)
# ============================================================

# Window positioning (macOS points)
start_x=0
start_y=0
offset_x=60    # horizontal spacing
offset_y=60    # vertical spacing
width=800
height=600

# Close the first blank Terminal window
osascript <<OSA
tell application "Terminal"
  if (count of windows) > 0 then
    close front window
  end if
end tell
OSA

for (( i=1; i<6; i++ )); do
  package="${packages[$i]}"
  name="${display_names[$i]}"

  echo $package
  echo $name

  pos_x=$((start_x + offset_x * i))
  pos_y=$((start_y + offset_y * i))

  window_title="FRACTAL - $name"
  tmp_script="/tmp/fractal_launch_$package.sh"

  # Create temporary launcher script
  cat > "$tmp_script" <<EOF
#!/bin/bash
set -e

# Ensure Cargo binaries are in PATH
export PATH="\$HOME/.cargo/bin:\$PATH"

# Go to workspace root
cd "$workspace_root" || exit 1
clear

sleep 0.2
cols=\$(tput cols)

ascii_lines=(
  '       ______ ____   ___    ______ ______ ___     __  '
  '      / ____// __ \ /   |  / ____//_  __//   |   / /  '
  '     / /_   / /_/ // /| | / /      / /  / /| |  / /   '
  '    / __/  / _, _// ___ |/ /___   / /  / ___ | / /___ '
  '   /_/    /_/ |_|/_/  |_|\____/  /_/  /_/  |_|/_____/ '
)

meta_lines=(
  ""
  "Framework for Real-time Autonomous Crypto Trading and Adaptive Learning"
  "$name - v0.5 - DARK HORIZON"
  ""
)

for line in "\${ascii_lines[@]}"; do
  pad=\$(( (cols - \${#line}) / 2 ))
  printf "%*s%s\\n" \$pad "" "\$line"
  sleep 0.15
done

echo
printf '=%.0s' \$(seq 1 \$cols); echo

for line in "\${meta_lines[@]}"; do
  pad=\$(( (cols - \${#line}) / 2 ))
  printf "%*s%s\\n" \$pad "" "\$line"
  sleep 0.15
done

printf '=%.0s' \$(seq 1 \$cols); echo
echo

sleep 1

# Run the package
cargo run --release -p "$package"

echo
read -p "Press ENTER to close this window..."
EOF

  chmod +x "$tmp_script"

  # Launch Terminal and position window
  osascript <<OSA
tell application "Terminal"
    # Each do script creates a new window
    set newTab to do script "/bin/bash --login '$tmp_script'"
    set bounds of front window to {$pos_x, $pos_y, $((pos_x + width)), $((pos_y + height))}
    delay 0.5
    set custom title of front window to "$window_title"
end tell
OSA

  echo "🚀 Launched $package in Terminal window"
done

echo "🎉 All FRACTAL modules launched successfully."
