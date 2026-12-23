#!/usr/bin/env bash
# Start the Tasqlet desktop app as it is in the working tree (see desktop/run.sh).
#
#   ./run.sh [ARGS...]            with hot reload
#   ./run.sh --release [ARGS...]  optimized build, then start it
#
# ARGS go to tasqlet: --toggle shows or hides its window.
exec "$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")/desktop/run.sh" "$@"
