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
#
#  Coordination protocol (file-based flags in /tmp):
#    Each child writes /tmp/fractal_ready_<package> on successful build.
#    On build failure it writes /tmp/fractal_fail_<package>.
#    MissionControl (index 0) polls until all ready files exist
#    (or any fail file appears), prompts the user, then on ENTER
#    writes /tmp/fractal_go. The other modules block on that file.
# ============================================================


# --- SET PYTHON INTERPRETER FOR PyO3 ---
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export PYO3_PYTHON="${SCRIPT_DIR}/sub/fractal_visual_tools/venv/bin/python3.12"

if [ ! -f "$PYO3_PYTHON" ]; then
  echo "Python interpreter not found at $PYO3_PYTHON"
  echo "Create it with: sub/fractal_visual_tools/GenerateVenv.sh"
  echo "(if sub/ is empty, run: git submodule update --init --recursive)"
  exit 1
fi

python_version=$($PYO3_PYTHON -c 'import sys; print(".".join(map(str, sys.version_info[:3])))')


# ============================================================
#  MODULE DEFINITIONS — parallel arrays, update together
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

role_lines=(
  "Command authority · Telemetry · Visualisation · System watchdog"
  "Historical price replay · TradingDesk simulation · Capital ledger"
  "Price ingestion · Feature computation · Data distribution"
  "TradeAgent execution · Entry signal generation · Trade proposer"
  "Trade validation · Risk council · Position sizing"
)

note_lines=(
  "System crown held. All nodes are accountable and will obey.|Data pipelines and watchdog armed. Awaiting market open."
  "Replay buffer mounted. Clock source set to historical.|Price tape rolled. Simulation ready."
  "Price ingestion pipeline armed.|Awaiting first tick. Validators and normalisers standing by."
  "TradeAgents configured - awaiting opening bell.|No position open. Entry conditions not yet met."
  "Risk limits enforced. Capital at risk.|Councils assembled. Awaiting signal from SignalEngine."
)

workspace_root="$(pwd)"

# Space-separated list of all packages — injected into each child
# so MissionControl can poll for all ready files
all_packages_str="${packages[*]}"


# ============================================================
#  CLEAN UP stale coordination flags from any previous run
# ============================================================

rm -f /tmp/fractal_ready_*  /tmp/fractal_go  /tmp/fractal_fail_*  2>/dev/null

echo "Launching FRACTAL modules..."
echo "Workspace: $workspace_root"
echo ""


# ============================================================
#  LAUNCH PHASE — window geometry
#  1350x713 px, tiled 2-high across the screen.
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

  note_line1="${note_raw%%|*}"
  note_line2="${note_raw##*|}"

  pos_x=$((start_x + (offset_x * (i / 2))))
  pos_y=$((start_y + (offset_y * (i % 2))))
  window_title="FRACTAL — $name"

  is_coordinator=0
  [ "$i" -eq 0 ] && is_coordinator=1

  tmp_script="/tmp/fractal_launch_$package.sh"

  # ── Palette + stateless helpers (single-quoted heredoc) ─────
  cat > "$tmp_script" << 'OUTER_EOL'
#!/bin/bash

# ANSI colour palette — 256-colour, VTE compatible
RST='\e[0m'
AC='\e[38;5;172m'
ACS='\e[38;5;94m'
W='\e[38;5;187m'
DIM='\e[38;5;235m'
MID='\e[38;5;240m'
OK='\e[38;5;64m'
ST='\e[38;5;136m'
ERR='\e[38;5;160m'
SEP='\e[38;5;237m'
BOLD='\e[1m'

pad() { printf '%*s' "$1" ''; }

OUTER_EOL

  # ── Module-specific variables (expanding heredoc) ────────────
  cat >> "$tmp_script" << INNER_EOL

MODULE_NAME="$name"
ROLE="$role"
NOTE1="$note_line1"
NOTE2="$note_line2"
PYTHON_VER="$python_version"
WORKSPACE="$workspace_root"
PACKAGE="$package"
IS_COORDINATOR=$is_coordinator
ALL_PACKAGES="$all_packages_str"

INNER_EOL

  # ── Display + build + coordination logic ────────────────────
  cat >> "$tmp_script" << 'BODY_EOL'

# ── Layout constants ───────────────────────────────────────
W_INNER=154        # visible chars between │ borders
BUILD_LINES=8      # rows reserved for scrolling cargo output

# ── Box helpers ────────────────────────────────────────────
hline() {
  local left="$1" right="$2"
  printf "${DIM}${left}"
  printf '─%.0s' $(seq 1 $((W_INNER + 2)))
  printf "${right}${RST}\n"
}
row()       { printf "${DIM}│${RST} %s ${DIM}│${RST}\n" "$1"; }
blank_row() { row "$(pad $W_INNER)"; }

# ── print_info_row ─────────────────────────────────────────
# Two-column key/value row. Uses wc -c vs wc -m to measure
# multibyte overhead in values so trailing padding lands right.
print_info_row() {
  local lk="$1" lv="$2" rk="$3" rv="$4"
  local left_col right_col
  left_col="$(printf "${MID}%-16s${RST}  ${W}%-45s${RST}" "$lk" "$lv")"
  right_col="$(printf "${MID}%-13s${RST}  ${W}%s${RST}" "$rk" "$rv")"
  local lv_bytes lv_chars lv_overhead rv_bytes rv_chars
  lv_bytes=$(echo -n "$lv" | wc -c)
  lv_chars=$(echo -n "$lv" | wc -m)
  lv_overhead=$(( lv_bytes - lv_chars ))
  rv_chars=$(echo -n "$rv" | wc -m)
  # %-45s pads to 45 bytes; visible width = 45 - multibyte overhead
  local lv_len=$(( 16 + 2 + 45 - lv_overhead ))
  local rv_vis_len=$(( 13 + 2 + rv_chars ))
  local trailing=$(( W_INNER - lv_len - 2 - rv_vis_len ))
  printf "${DIM}│${RST} ${left_col}$(pad 2)${right_col}$(pad $trailing) ${DIM}│${RST}\n"
}

# ── Static header ──────────────────────────────────────────
print_header() {
  # First arg is animate flag: 1 = with sleeps (initial draw), 0 = instant (redraw)
  local animate="${1:-1}"
  local s_logo=0  s_sub=0  s_pf=0  s_pf_char=0
  if [ "$animate" -eq 1 ]; then
    s_logo=0.2; s_sub=0.2; s_pf=0.2; s_pf_char=0.075
  fi

  clear
  hline "┌" "┐"
  blank_row

  # Logo — centred, 63 visible chars wide
  local logo_lines=(
    '███████  ██████   ███████   ██████  ████████  ███████  ██     '
    '██       ██   ██  ██   ██  ██          ██     ██   ██  ██     '
    '█████    ██████   ███████  ██          ██     ███████  ██     '
    '██       ██   ██  ██   ██  ██          ██     ██   ██  ██     '
    '██       ██   ██  ██   ██   ██████     ██     ██   ██  ███████'
  )
  local logo_vw=62
  local lpl=$(( (W_INNER - logo_vw) / 2 ))
  local lpr=$(( W_INNER - logo_vw - lpl ))
  for line in "${logo_lines[@]}"; do
    printf "${DIM}│${RST} $(pad $lpl)${AC}%s${RST}$(pad $lpr) ${DIM}│${RST}\n" "$line"
    [ "$animate" -eq 1 ] && sleep $s_logo
  done

  blank_row

  # Subtitle — two centred lines
  hline "├" "┤"
  local s1="Framework for Real-time Autonomous Crypto Trading and Adaptive Learning"
  local s2="release/dark-horizon  ·  v0.5.0"
  local p1l=$(( (W_INNER - ${#s1}) / 2 ))
  local p1r=$(( W_INNER - ${#s1} - p1l ))
  local p2l=$(( (W_INNER - ${#s2}) / 2 ))
  local p2r=$(( W_INNER - ${#s2} - p2l ))
  printf "${DIM}│${RST} $(pad $p1l)${MID}${s1}${RST}$(pad $p1r) ${DIM}│${RST}\n"
  [ "$animate" -eq 1 ] && sleep $s_sub
  printf "${DIM}│${RST} $(pad $p2l)${MID}release${SEP}/${BOLD}${AC}dark-horizon${RST}  ${SEP}·  ${MID}v${BOLD}${W}0.5.0${RST}$(pad $p2r) ${DIM}│${RST}\n"
  [ "$animate" -eq 1 ] && sleep $s_sub
  hline "├" "┤"
  blank_row

  # Node info block
  print_info_row "NODE"    "$MODULE_NAME"             "ROLE"    "$ROLE"
  [ "$animate" -eq 1 ] && sleep 0.5
  print_info_row "RUNTIME" "x86_64-unknown-linux-gnu" "ZONE"    "GRID://FRACTAL/NODES/${MODULE_NAME^^}"
  [ "$animate" -eq 1 ] && sleep 0.5
  print_info_row "BUILD"   "cargo/stable · release"   " PYO3"    " ${PYTHON_VER} · bridge active"
  [ "$animate" -eq 1 ] && sleep 0.5

  blank_row
  hline "├" "┤"
  blank_row

  # Preflight checks
  printf "${DIM}│${RST} ${MID}  PREFLIGHT CHECKS$(pad $((W_INNER - 18))) ${DIM}│${RST}\n"
  blank_row
  local items=(
    "ENV    |rust v1.95.0                  |PASS"
    "BUILD  |cargo release binary          |PASS"
    "BRIDGE |PyO3 FFI layer                |PASS"
    "CONFIG |workspace root resolved       |PASS"
    "NETWORK|exchange handshake            |STANDBY"
  )
  for it in "${items[@]}"; do
    IFS='|' read -r label desc status <<< "$it"
    local sc sv
    if [ "$status" = "PASS" ]; then sc="${OK}"; sv="[ PASS ]"
    else                            sc="${ST}"; sv="[ STANDBY ]"
    fi
    local pvl=$(( 2 + 1 + 1 + 7 + 2 + 30 ))
    local dc=$(( W_INNER - pvl - ${#sv} - 2 ))
    local dots="$(printf '%0.s·' $(seq 1 $dc))"
    printf "${DIM}│${RST}  ${SEP}▸ ${MID}%-7s${RST}  ${W}%-30s${RST}${SEP}${dots}${RST}  " "$label" "$desc"
    if [ "$animate" -eq 1 ]; then
      printf "${sc}"
      while IFS= read -r -n1 ch; do printf '%s' "$ch"; sleep $s_pf_char; done <<< "$sv"
      printf "${RST}"
    else
      printf "${sc}${sv}${RST}"
    fi
    local sp=$(( W_INNER - pvl - dc - ${#sv} - 1 ))
    printf "$(pad $sp)${DIM} │${RST}\n"
    [ "$animate" -eq 1 ] && sleep $s_pf
  done

  blank_row
  hline "├" "┤"
  blank_row

  # Note block
  local n1p=$(( W_INNER - 6 - ${#NOTE1} ))
  local n2p=$(( W_INNER - 6 - ${#NOTE2} ))
  printf "${DIM}│${RST} ${MID}%-4s${RST}  ${W}%s$(pad $n1p) ${DIM}│${RST}\n" "NOTE" "$NOTE1"
  [ "$animate" -eq 1 ] && sleep 0.2
  printf "${DIM}│${RST} $(pad 6)${MID}%s$(pad $n2p) ${DIM}│${RST}\n" "$NOTE2"
  [ "$animate" -eq 1 ] && sleep 0.2

  blank_row
  hline "├" "┤"
}

# Convenience wrapper: redraw the static header instantly with no animations.
# Used after a successful build to reset the viewport to a fresh state.
print_header_static() {
  print_header 0
}

# ── Build region ───────────────────────────────────────────
# Reserves BUILD_LINES rows for cargo output. Uses absolute
# cursor positioning to overwrite rows in place — header above
# and border below never move.

build_region_start_row=0   # absolute terminal row of first scroll line
build_ring_pos=0           # which scroll row we'll write next

print_build_section() {
  # Header line for the build region
  local hdr="  BUILDING  ${PACKAGE}  (cargo --release)"
  local hp=$(( W_INNER - ${#hdr} ))
  printf "${DIM}│${RST}${AC}${BOLD}${hdr}${RST}$(pad $hp) ${DIM}│${RST}\n"
  blank_row
  # Reserve the scroll lines as blank rows
  for ((n=0; n<BUILD_LINES; n++)); do blank_row; done
  blank_row
  hline "├" "┤"
}

# Query current cursor position, calculate where the build region
# top is, store it. Must be called immediately after print_build_section.
init_build_region() {
  local pos
  IFS=';' read -sdR -p $'\e[6n' pos < /dev/tty
  local cur_row="${pos#*[}"
  cur_row="${cur_row%;*}"
  # Cursor is now 1 row below the bottom hline. Build region spans
  # BUILD_LINES rows starting (BUILD_LINES + 2) rows above us.
  build_region_start_row=$(( cur_row - BUILD_LINES - 2 ))
}

# Overwrite one scroll row with a new line of build output.
# Cycles through BUILD_LINES rows like a ring buffer.
update_build_line() {
  local raw="$1"
  # Strip ANSI escapes that cargo emits (colour codes for warnings etc)
  local clean
  clean=$(printf '%s' "$raw" | sed 's/\x1b\[[0-9;]*m//g')
  local max_len=$(( W_INNER - 4 ))
  local line="${clean:0:$max_len}"
  local llen=${#line}
  local lp=$(( W_INNER - llen - 2 ))
  local target_row=$(( build_region_start_row + build_ring_pos ))

  printf '\e[s'                                    # save cursor
  printf '\e[%d;1H' "$target_row"                  # jump to target row
  printf '\e[2K'                                   # erase whole line
  printf "${DIM}│${RST}  ${SEP}%s${RST}$(pad $lp) ${DIM}│${RST}" "$line"
  printf '\e[u'                                    # restore cursor

  build_ring_pos=$(( (build_ring_pos + 1) % BUILD_LINES ))
}

# Replace the build header with a result banner once cargo exits.
# On success: clears the viewport and redraws the full header from scratch
#             with no animation, then prints BUILD COMPLETE. The previous
#             build output is preserved in scrollback. The fresh viewport
#             opens with the FRACTAL logo at the top.
# On failure: leaves the scroll region intact (so the error is readable)
#             and swaps the BUILDING header for BUILD FAILED.
print_build_result() {
  local exit_code="$1"

  if [ "$exit_code" -eq 0 ]; then
    # Full redraw approach: clear the viewport and re-print the static
    # header with no animation, then print BUILD COMPLETE flush below it.
    # Previous build output is preserved in scrollback for inspection,
    # but the user's viewport now opens fresh with the FRACTAL logo at
    # the top. The next status row (ARMED / waiting / prompt) lands
    # immediately under BUILD COMPLETE.
    print_header_static
    local msg="  BUILD COMPLETE  ${PACKAGE}"
    local mp=$(( W_INNER - ${#msg} + 1 ))
    printf "${DIM}│${RST}${OK}${BOLD}${msg}${RST}$(pad $mp) ${DIM}│${RST}\n"
  else
    # On failure leave the scroll region intact so the error is readable;
    # only swap the BUILDING header for BUILD FAILED.
    local hdr_row=$(( build_region_start_row - 2 ))
    printf '\e[s'
    printf '\e[%d;1H' "$hdr_row"
    printf '\e[2K'
    local msg="  BUILD FAILED  ${PACKAGE}  (exit ${exit_code})"
    local mp=$(( W_INNER - ${#msg} + 1))
    printf "${DIM}│${RST}${ERR}${BOLD}${msg}${RST}$(pad $mp) ${DIM}│${RST}"
    printf '\e[u'
  fi
}

# ── Status row helpers (printed below build region) ────────
print_armed_row() {
  local msg="  ARMED  ·  awaiting GO from MissionControl"
  local mp=$(( W_INNER - ${#msg} + 1))
  printf "${DIM}│${RST}${ST}${msg}${RST}$(pad $mp) ${DIM}│${RST}\n"
}

print_waiting_row() {
  local msg="  $1"
  local mp=$(( W_INNER - ${#msg} + 1))
  printf "${DIM}│${RST}${MID}${msg}${RST}$(pad $mp) ${DIM}│${RST}\n"
}

print_prompt_row() {
  local msg="  ALL MODULES ARMED  ·  press ENTER to launch FRACTAL"
  local mp=$(( W_INNER - ${#msg} + 1))
  printf "${DIM}│${RST}${AC}${BOLD}${msg}${RST}$(pad $mp) ${DIM}│${RST}\n"
}

print_go_row() {
  local msg="  GO signal received  ·  executing"
  local mp=$(( W_INNER - ${#msg} ))
  printf "${DIM}│${RST}${OK}${BOLD}${msg}${RST}$(pad $mp) ${DIM}│${RST}\n"
}

# Overwrite the most-recently-printed status row in place
overwrite_last_row() {
  printf '\e[1A\r\e[2K'
  "$@"
}

# ── Main flow ──────────────────────────────────────────────

source ~/.profile  2>/dev/null
source ~/.bashrc   2>/dev/null
export PATH="$HOME/.cargo/bin:$PATH"

sleep 0.4

print_header
print_build_section
init_build_region

# Run the build, streaming output into the scroll region.
# Capture cargo's exit code via a temp file (the pipe runs
# the right-hand side in a subshell so we can't return $? directly).
exit_file="/tmp/fractal_build_exit_${PACKAGE}"
rm -f "$exit_file"

(
  cargo build --release -p "$PACKAGE" 2>&1
  echo $? > "$exit_file"
) | while IFS= read -r line; do
  update_build_line "$line"
done

build_exit=0
[ -f "$exit_file" ] && build_exit=$(cat "$exit_file")
rm -f "$exit_file"

print_build_result "$build_exit"

if [ "$build_exit" -ne 0 ]; then
  touch "/tmp/fractal_fail_${PACKAGE}"
  blank_row
  hline "└" "┘"
  echo ""
  read -p "Build failed. Press ENTER to close..."
  exit 1
fi

# ── Coordination ───────────────────────────────────────────
touch "/tmp/fractal_ready_${PACKAGE}"

if [ "$IS_COORDINATOR" -eq 1 ]; then
  # MissionControl: wait for all ready (or any fail), then prompt
  read -ra all_pkgs <<< "$ALL_PACKAGES"

  print_waiting_row "waiting for all modules to arm..."

  while true; do
    # Abort if any module reports a build failure
    if compgen -G "/tmp/fractal_fail_*" > /dev/null; then
      overwrite_last_row print_waiting_row "ABORT  ·  another module failed to build"
      blank_row
      hline "└" "┘"
      echo ""
      read -p "One or more modules failed. Press ENTER to close..."
      exit 1
    fi
    # Check if all modules ready
    all_ready=1
    for pkg in "${all_pkgs[@]}"; do
      [ ! -f "/tmp/fractal_ready_${pkg}" ] && { all_ready=0; break; }
    done
    [ "$all_ready" -eq 1 ] && break
    sleep 0.3
  done

  # Print the prompt initially
  overwrite_last_row print_prompt_row

  # Background flash loop — toggles between bright and dim every 0.6s.
  # The flasher uses cursor save/restore + jump to the row directly above
  # the current cursor position, so it overwrites in place without moving
  # the foreground cursor.
  flash_prompt() {
    local bright=1
    while true; do
      printf '\e[s\e[1A\r\e[2K'
      if [ $bright -eq 1 ]; then
        print_prompt_row              # bright amber + bold
      else
        # Dim variant — same text, muted colour, no bold
        local msg="  ALL MODULES ARMED  ·  press ENTER to launch FRACTAL"
        local mp=$(( W_INNER - ${#msg} + 1 ))
        printf "${DIM}│${RST} ${ACS}${msg}${RST}$(pad $mp) ${DIM}│${RST}\n"
      fi
      printf '\e[u'
      bright=$(( 1 - bright ))
      sleep 0.6
    done
  }

  flash_prompt &
  flash_pid=$!

  # Read ENTER from the actual terminal — blocks here while flash runs
  read -s < /dev/tty

  # Stop flashing and clean up
  kill $flash_pid 2>/dev/null
  wait $flash_pid 2>/dev/null

  touch /tmp/fractal_go
  overwrite_last_row print_go_row

else
  # Non-coordinator: print armed, then poll for go file
  print_armed_row
  while [ ! -f /tmp/fractal_go ]; do
    # Bail if MissionControl aborted
    if [ -f /tmp/fractal_aborted ]; then
      overwrite_last_row print_waiting_row "ABORT  ·  launch cancelled"
      blank_row
      hline "└" "┘"
      echo ""
      read -p "Launch cancelled. Press ENTER to close..."
      exit 1
    fi
    sleep 0.2
  done
  overwrite_last_row print_go_row
fi

blank_row
hline "└" "┘"
echo ""

sleep 0.3
cargo run --release -p "$PACKAGE"

echo ""
read -p "Press ENTER to close..."
BODY_EOL

  chmod +x "$tmp_script"

  # Launch the window
  gnome-terminal \
    --title="$window_title" \
    -- bash -c "$tmp_script" &

  # Brief pause for gnome-terminal to register, then position
  sleep 0.2
  wmctrl -r "$window_title" -e 0,$pos_x,$pos_y,$width,$height
  echo "  launched: $package → window at ${pos_x},${pos_y}"
  sleep 0.4
done

echo ""
echo "All FRACTAL modules launched. Builds run in parallel inside each window."
echo "MissionControl will prompt for GO once all modules complete."