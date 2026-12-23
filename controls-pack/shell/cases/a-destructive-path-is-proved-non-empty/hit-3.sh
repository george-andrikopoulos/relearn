#!/usr/bin/env bash
# expect: sg:destructive-path-unproved
root=$1
chown -R app "/srv/$root"
find "$root/" -delete
