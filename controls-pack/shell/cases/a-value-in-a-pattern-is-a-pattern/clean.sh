#!/usr/bin/env bash
# test: any-value-comes-back.sh @
touch conf || exit
case $1 in
    set)
        k=$2 v=$3 awk 'index($0, ENVIRON["k"] "=") != 1 { print } END { print ENVIRON["k"] "=" ENVIRON["v"] }' conf >conf.new &&
            mv -- conf.new conf ;;
    *)
        while IFS= read -r line; do
            case $line in "$2="*) printf '%s\n' "${line#"$2="}" ;; *) ;; esac
        done <conf ;;
esac
