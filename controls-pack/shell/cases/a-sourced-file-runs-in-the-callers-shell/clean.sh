# test: sourced-leaves-no-trace.sh @ pick
# shellcheck shell=bash
pick() (
    set +eu
    IFS=,
    if [ -n "${PICK_DIR-}" ]; then printf '%s\n' "$PICK_DIR"; fi
)
