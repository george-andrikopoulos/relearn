# test: sourced-leaves-no-trace.sh @ pick
# shellcheck shell=bash
pick() { if [ -n "$PICK_DIR" ]; then echo "$PICK_DIR"; fi; }
