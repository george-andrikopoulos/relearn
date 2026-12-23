#!/usr/bin/env bash
# expect: sg:loop-body-reads-stdin
while IFS= read -r db; do
    psql "$db" -c 'select 1'
    docker exec -i "$db" cat
done <databases.txt
