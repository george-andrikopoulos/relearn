#!/usr/bin/env bash
# A chain entry point: runs the invoker, which runs the gate.
bash scripts/invoker.sh || exit 1
