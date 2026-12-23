#!/usr/bin/env bash
# expect: sg:function-ends-in-a-message
export_key() {
    openssl pkcs12 -export -out "$1"
    echo "Success: exported"
}
export_key "$1"
