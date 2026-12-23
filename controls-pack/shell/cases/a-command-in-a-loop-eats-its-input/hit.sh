#!/usr/bin/env bash
# expect: SC2095 sg:loop-body-reads-stdin
while read -r host; do
    ssh "$host" uptime
done <hosts.txt
