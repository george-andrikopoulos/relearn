#!/usr/bin/env bash
set -e
shopt -s inherit_errexit
build() { make all; make test; }
build
