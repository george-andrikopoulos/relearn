#!/usr/bin/env bash
# test: fails-with-its-tool.sh @ git
save() {
    git --version >version.txt
    if [ -n "${verbose:-}" ]; then echo ok; fi
}
save
