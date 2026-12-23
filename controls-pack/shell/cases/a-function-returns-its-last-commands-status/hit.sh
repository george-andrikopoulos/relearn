#!/usr/bin/env bash
# expect: sg:function-ends-in-test-and
export_key() {
    openssl pkcs12 -export -out "$1" || return
    [ -n "$verbose" ] && echo "exported"
}
export_key "$1"
