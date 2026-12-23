#!/usr/bin/env bash
# expect: sg:value-in-a-sed-script
# test: any-value-comes-back.sh @
touch conf || exit
case $1 in
    set)
        if grep -q "^$2=" conf; then sed -i "s/^$2=.*/$2=$3/" conf
        else printf '%s=%s\n' "$2" "$3" >>conf; fi ;;
    *) sed -n "s/^$2=//p" conf ;;
esac
