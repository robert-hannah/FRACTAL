#!/bin/bash

# ============================================================
#  FRACTAL Build & Launch Script
#  Ensures correct Python environment for PyO3 integrations
#  Terminal aesthetic: Marathon/GTFO — FiraCode Nerd Font Mono
#
#  Font setup (one-time):
#    curl -fsSL https://raw.githubusercontent.com/ryanoasis/nerd-fonts/master/install.sh | bash -s -- FiraCode
#    fc-cache -fv
#  Then set your gnome-terminal profile:
#    Font     → FiraCode Nerd Font Mono, size 13
#    BG color → #07070a
#    FG color → #7a7a6a
# ============================================================


# --- SET PYTHON INTERPRETER FOR PyO3 ---
export PYO3_PYTHON="/home/rob/Desktop/Projects/FRACTAL/ACT3/fractal/sub/fractal_visual_tools/venv/bin/python"

# --- Verify interpreter exists ---
if [ ! -f "$PYO3_PYTHON" ]; then
  echo "Python interpreter not found at $PYO3_PYTHON"
  exit 1
fi

python_version=$($PYO3_PYTHON -c 'import sys; print(".".join(map(str, sys.version_info[:3])))')


# ============================================================
#  MODULE DEFINITIONS
#  Each array index corresponds to one module.
#  Parallel arrays keep related data aligned — update all
#  four arrays together when adding/removing a module.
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

# Short descriptor shown in the NODE INFO block (ROLE field)
role_lines=(
  "Orchestration · Signal routing · System state"
  "Historical simulation · Strategy validation"
  "Feed ingestion · Normalisation · Distribution"
  "Feature extraction · Entry signal generation"
  "Sizing · Risk limits · Execution gateway"
)

# Per-module flavour text shown in the NOTE block at the bottom.
# Two lines per entry — pipe-delimited. Adjust to taste.
note_lines=(
  "All subsystems nominal. Routing authority passed to MissionControl.|Signal arbitration active. Awaiting market open."
  "Replay buffer mounted. Clock source set to historical.|Live feed suppressed. Simulation ready."
  "Kraken WebSocket primed. Ingestion pipeline armed.|Awaiting first tick. Feed normalisation standing by."
  "Feature map loaded. Watching for confluence.|No position open. Entry conditions not yet met."
  "Position limits enforced. Capital at risk: £0.00.|Awaiting signal from SignalEngine. Execution gateway armed."
)

# Absolute path to workspace root
workspace_root="$(pwd)"


# ============================================================
#  BUILD PHASE
# ============================================================

echo "Building FRACTAL modules..."
echo "Workspace: $workspace_root"
echo ""

for package in "${packages[@]}"; do
  echo "  building $package..."
  cargo build --release -p "$package"
  if [ $? -ne 0 ]; then
    echo "  FAILED: $package — aborting."
    exit 1
  fi
  echo "  ok: $package"
done

echo ""
echo "All modules built. Launching..."


# ============================================================
#  LAUNCH PHASE — window geometry
#
#  1350x713 px windows, tiled 2-high across the screen.
#  Columns advance every 2 modules (i / 2).
#  Rows alternate top/bottom   (i % 2).
# ============================================================

start_x=0
start_y=0
offset_x=1300
offset_y=672
width=1350
height=713

for i in "${!packages[@]}"; do
  package="${packages[$i]}"
  name="${display_names[$i]}"
  role="${role_lines[$i]}"
  note_raw="${note_lines[$i]}"

  # Split the pipe-delimited note into two lines
  note_line1="${note_raw%%|*}"
  note_line2="${note_raw##*|}"

  pos_x=$((start_x + (offset_x * (i / 2))))
  pos_y=$((start_y + (offset_y * (i % 2))))
  window_title="FRACTAL — $name"

  # Build the per-module launch script into /tmp.
  # The heredoc uses single-quoted 'EOL' to prevent the outer shell
  # from expanding variables — all $ references belong to the child shell.
  tmp_script="/tmp/fractal_launch_$package.sh"

  cat > "$tmp_script" << 'OUTER_EOL'
#!/bin/bash

# ── ANSI colour palette ────────────────────────────────────
# 256-colour escapes; compatible with any VTE-based terminal.
RST='\e[0m'
AC='\e[38;5;172m'        # amber — primary accent
ACB='\e[1;38;5;172m'     # amber bold
ACS='\e[38;5;94m'        # amber shadow / dim accent
W='\e[38;5;187m'         # near-white — data values
DIM='\e[38;5;235m'       # structural chrome / borders
MID='\e[38;5;240m'       # secondary labels
OK='\e[38;5;64m'         # muted green — PASS
ST='\e[38;5;136m'        # standby — dull amber
SEP='\e[38;5;237m'       # separator dots / dividers
BOLD='\e[1m'

# ── Typewriter helper ──────────────────────────────────────
# Prints a string character by character with a short delay.
# Usage: typewrite <delay_seconds> <colour_escape> <string>
typewrite() {
  local delay="$1"
  local colour="$2"
  local text="$3"
  local char
  printf "${colour}"
  while IFS= read -r -n1 char; do
    printf '%s' "$char"
    sleep "$delay"
  done <<< "$text"
  printf "${RST}"
}

# ── Padding helper ─────────────────────────────────────────
# Returns a string of <n> spaces.
pad() { printf '%*s' "$1" ''; }

OUTER_EOL

  # Now append the module-specific variables and the main display logic.
  # We switch to a normal (expanding) heredoc here so that the outer
  # shell substitutes $name, $role, $note_line1, $note_line2.
  cat >> "$tmp_script" << INNER_EOL

# ── Module identity (injected by outer launch script) ──────
MODULE_NAME="$name"
ROLE="$role"
NOTE1="$note_line1"
NOTE2="$note_line2"
PYTHON_VER="$python_version"
WORKSPACE="$workspace_root"
PACKAGE="$package"

INNER_EOL

  # Remainder of display logic — single-quoted so child shell owns it
  cat >> "$tmp_script" << 'BODY_EOL'

# ── Border width ───────────────────────────────────────────
# Fixed at 154 inner characters to match 1350px
# The outer box chars (│ + space each side) consume 4 cols
W_INNER=154

# Helper: print a full-width border line between two corner/tee chars
hline() {
  local left="$1" right="$2"
  printf "${DIM}${left}"
  printf '─%.0s' $(seq 1 $((W_INNER + 2)))
  printf "${right}${RST}\n"
}

# Helper: print a content row — left border, content, right border.
# The caller is responsible for making content exactly W_INNER chars wide.
row() {
  printf "${DIM}│${RST} %s ${DIM}│${RST}\n" "$1"
}

# Helper: print a blank row
blank_row() {
  row "$(pad $W_INNER)"
}

clear
sleep 0.4

# ── TOP BORDER ─────────────────────────────────────────────
printf "${DIM}┌"
printf '─%.0s' $(seq 1 $((W_INNER + 2)))
printf "┐${RST}\n"

blank_row

# ── LOGO — FRACTAL in block letters ────────────────────────
# Each glyph is 7 cols wide + 1 col gap. Logo is left-padded
# by 4 spaces to sit comfortably inside the border.
logo_lines=(
  '  ███████  ██████   ███████   ██████  ████████  ███████  ██      '
  '  ██       ██   ██  ██   ██  ██          ██     ██   ██  ██      '
  '  █████    ██████   ███████  ██          ██     ███████  ██      '
  '  ██       ██   ██  ██   ██  ██          ██     ██   ██  ██      '
  '  ██       ██   ██  ██   ██   ██████     ██     ██   ██  ███████ '
)
logo_vis_width=65
logo_pad_left=$(( (W_INNER - logo_vis_width) / 2 ))
logo_pad_right=$(( W_INNER - logo_vis_width - logo_pad_left ))

sleep 0.8
for line in "${logo_lines[@]}"; do
  printf "${DIM}│${RST} $(pad $logo_pad_left)${AC}%s${RST}$(pad $logo_pad_right) ${DIM}│${RST}\n" "$line"
  sleep 0.2
done

blank_row
sleep 0.5

# ── SUBTITLE BAR ───────────────────────────────────────────
hline "├" "┤"

# Visible strings — used for padding calculations (no escape codes)
sub_vis1="Framework for Real-time Autonomous Crypto Trading and Adaptive Learning"
sub_vis2="release/dark-horizon  ·  v0.5.0"

# Centred left-pad for each line: (W_INNER - visible_length) / 2
sub_pad1_left=$(( (W_INNER - ${#sub_vis1}) / 2 ))
sub_pad1_right=$(( W_INNER - ${#sub_vis1} - sub_pad1_left ))
sub_pad2_left=$(( (W_INNER - ${#sub_vis2}) / 2 ))
sub_pad2_right=$(( W_INNER - ${#sub_vis2} - sub_pad2_left ))

printf "${DIM}│${RST} $(pad $sub_pad1_left)${MID}${sub_vis1}${RST}$(pad $sub_pad1_right) ${DIM}│${RST}\n"
sleep 0.2
printf "${DIM}│${RST} $(pad $sub_pad2_left)${MID}release${SEP}/${BOLD}${AC}dark-horizon${RST}  ${SEP}·  ${MID}v${BOLD}${W}0.5.0${RST}$(pad $sub_pad2_right) ${DIM}│${RST}\n"
sleep 0.2

hline "├" "┤"
blank_row

# ── NODE INFO BLOCK ────────────────────────────────────────
# Two columns: left=node identity, right=build info.
# Each column is ~66 chars of visible content.

print_info_row() {
  local lk="$1" lv="$2" rk="$3" rv="$4"
  local left_col="$(printf "${MID}%-16s${RST}  ${W}%-45s${RST}" "$lk" "$lv")"
  local right_col="$(printf "${MID}%-13s${RST}  ${W}%s${RST}" "$rk" "$rv")"
  # Multibyte overhead: bytes minus visible characters, for each value
  local lv_bytes=$(echo -n "$lv" | wc -c)
  local lv_chars=$(echo -n "$lv" | wc -m)
  local lv_overhead=$(( lv_bytes - lv_chars ))
  local rv_bytes=$(echo -n "$rv" | wc -c)
  local rv_chars=$(echo -n "$rv" | wc -m)
  local rv_overhead=$(( rv_bytes - rv_chars ))
  # %-45s pads to 45 bytes, so visible width of lv col is 45 - lv_overhead
  local lv_len=$(( 16 + 2 + 45 - lv_overhead ))
  local gap=2
  local rv_vis_len=$(( 13 + 2 + rv_chars ))
  local total_vis=$(( lv_len + gap + rv_vis_len ))
  local trailing=$(( W_INNER - total_vis ))
  printf "${DIM}│${RST} ${left_col}$(pad $gap)${right_col}$(pad $trailing) ${DIM}│${RST}\n"
}

print_info_row "NODE" "$MODULE_NAME" "ROLE" "$ROLE"
sleep 0.2
print_info_row "RUNTIME" "x86_64-unknown-linux-gnu" "ZONE" "GRID://FRACTAL/NODES/${MODULE_NAME^^}"
sleep 0.2
print_info_row "BUILD" "cargo/stable · release" " PYO3" " ${PYTHON_VER} · bridge active"
sleep 0.2

blank_row
hline "├" "┤"
blank_row

# ── PREFLIGHT CHECKLIST ────────────────────────────────────
# Label column is fixed at 8 chars, description at 30,
# dot leader fills to status tag.

printf "${DIM}│${RST} ${MID}  PREFLIGHT CHECKS$(pad $((W_INNER - 18))) ${DIM}│${RST}\n"
sleep 0.2
blank_row

preflight_items=(
  "ENV    |python interpreter            |PASS"
  "BUILD  |cargo release binary          |PASS"
  "BRIDGE |PyO3 ffi layer                |PASS"
  "CONFIG |workspace root resolved       |PASS"
  "NETWORK|exchange handshake            |STANDBY"
)

for item in "${preflight_items[@]}"; do
  IFS='|' read -r label desc status <<< "$item"

  if [ "$status" = "PASS" ]; then
    status_str="${OK}[ PASS ]${RST}"
    status_vis="[ PASS ]"
  else
    status_str="${ST}[ STANDBY ]${RST}"
    status_vis="[ STANDBY ]"
  fi

  # Dot leader fills remaining space between desc and status
  prefix_vis_len=$(( 2 + 1 + 1 + 7 + 2 + 30 ))   # = 43, always constant
  dots_count=$((W_INNER - prefix_vis_len - ${#status_vis} - 2))
  dots="$(printf '%0.s·' $(seq 1 $dots_count))"

  printf "${DIM}│${RST}  ${SEP}▸ ${MID}%-7s${RST}  ${W}%-30s${RST}${SEP}${dots}${RST}  " "$label" "$desc"

  # Typewriter effect on the status tag only
  typewrite 0.2 "" ""   # flush position
  if [ "$status" = "PASS" ]; then
    typewrite 0.05 "${OK}" "$status_vis"
  else
    typewrite 0.05 "${ST}" "$status_vis"
  fi

  # Close the border — we need to account for position manually
  # since typewrite doesn't advance via row()
  status_pad=$((W_INNER - prefix_vis_len - dots_count - ${#status_vis} - 1))
  printf "$(pad $status_pad)${DIM} │${RST}\n"

  sleep 0.35
done

blank_row
hline "├" "┤"
blank_row

# ── PER-MODULE NOTE ────────────────────────────────────────
note1_pad=$((W_INNER - 11 - ${#NOTE1}))
note2_pad=$((W_INNER - 11 - ${#NOTE2}))

printf "${DIM}│${RST}  ${MID}NOTE      ${RST}${W}%s$(pad $note1_pad) ${DIM}│${RST}\n" "$NOTE1"
printf "${DIM}│${RST}  $(pad 10)${MID}%s$(pad $note2_pad) ${DIM}│${RST}\n" "$NOTE2"

blank_row

# ── SEPARATOR + EXECUTING ─────────────────────────────────
sep_line="$(printf '─%.0s' $(seq 1 $((W_INNER - 2))))"
printf "${DIM}│${RST}  ${SEP}${sep_line}  ${DIM}│${RST}\n"
blank_row

printf "${DIM}│${RST}  "
typewrite 0.05 "${ACS}" "  executing"
printf "${SEP} ···${RST}$(pad $((W_INNER - 17)))  ${DIM}│${RST}\n"
sleep 0.1

blank_row
printf "${DIM}└"
printf '─%.0s' $(seq 1 $((W_INNER + 2)))
printf "┘${RST}\n"

echo ""

# ── SOURCE ENV AND RUN ─────────────────────────────────────
source ~/.profile  2>/dev/null
source ~/.bashrc   2>/dev/null
export PATH="$HOME/.cargo/bin:$PATH"

sleep 0.8
cargo run --release -p "$PACKAGE"

echo ""
read -p "Press ENTER to close..."
BODY_EOL

  chmod +x "$tmp_script"

  # Launch terminal window
  gnome-terminal \
    --title="$window_title" \
    -- bash -c "$tmp_script" &

  # Give gnome-terminal just enough time to register the window
  # before wmctrl tries to find it by title
  sleep 0.2

  # Resize and position — fires as soon as the window exists
  wmctrl -r "$window_title" -e 0,$pos_x,$pos_y,$width,$height

  echo "  launched: $package → window at ${pos_x},${pos_y}"

  # Stagger between modules so windows don't all spawn simultaneously
  sleep 0.4
done

echo ""
echo "All FRACTAL modules launched."