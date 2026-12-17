#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CXX="${CXX:-g++}"
TMP="${TMPDIR:-/tmp}"
suffix="${CXX//+/p}"
joint_bin="$TMP/symtropy-joint-error-san-$suffix"
higher_bin="$TMP/symtropy-higher-order-san-$suffix"
"$CXX" -O0 -g0 -std=c++20 -Wall -Wextra -Wpedantic -Werror \
  -DLNR_EPISODES=4 -DLNR_CALIBRATION_SAMPLES=1024 \
  -fsanitize=address,undefined -fno-omit-frame-pointer \
  "$ROOT/benchmarks/rendering/probes/joint-error-probe.cpp" -o "$joint_bin"
ASAN_OPTIONS=detect_leaks=1:halt_on_error=1 UBSAN_OPTIONS=halt_on_error=1 \
  "$joint_bin" > "$TMP/joint-error-san-$suffix.csv"
"$CXX" -O0 -g0 -std=c++20 -Wall -Wextra -Wpedantic -Werror \
  -DLNR_CONFORMAL_SAMPLES=512 -DLNR_CURVATURE_SAMPLES=1000 \
  -fsanitize=address,undefined -fno-omit-frame-pointer \
  "$ROOT/benchmarks/rendering/probes/conformal-and-curvature-probe.cpp" -o "$higher_bin"
ASAN_OPTIONS=detect_leaks=1:halt_on_error=1 UBSAN_OPTIONS=halt_on_error=1 \
  "$higher_bin" > "$TMP/higher-order-san-$suffix.csv"
echo "temporal_evidence_asan_ubsan=PASS compiler=$CXX"
