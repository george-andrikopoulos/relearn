#!/usr/bin/env bash
arch=$(uname -m) || exit
class=$(od -An -tx1 -j4 -N1 /bin/sh) || exit
curl -fsSLO "https://own.example/tool-$arch-${class# }"
