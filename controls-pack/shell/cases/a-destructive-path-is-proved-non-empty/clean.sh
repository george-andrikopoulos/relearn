#!/usr/bin/env bash
root=$1
rm -rf -- "${root:?}/build" "${root:?}/"*
chown -R app "/srv/${root:?}"
