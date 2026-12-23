#!/usr/bin/env bash
# expect: sg:architecture-from-uname-alone
arch=$(uname -m) || exit
curl -fsSLO "https://own.example/tool-$arch"
