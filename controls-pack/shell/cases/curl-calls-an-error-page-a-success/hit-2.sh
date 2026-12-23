#!/usr/bin/env bash
# expect: sg:download-piped-to-shell
curl -fsSL https://example.com/install | sh || exit
