#!/usr/bin/env bash
cd "$1" || exit
( cd src && make )
if cd build; then make; fi
