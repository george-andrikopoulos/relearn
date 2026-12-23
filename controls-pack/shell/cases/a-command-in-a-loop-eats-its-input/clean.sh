#!/usr/bin/env bash
while read -r -u 3 host; do
    ssh "$host" uptime
done 3<hosts.txt
while read -r db; do
    psql "$db" -c 'select 1' </dev/null
done <databases.txt
