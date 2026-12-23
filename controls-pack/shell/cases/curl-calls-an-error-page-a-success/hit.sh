#!/usr/bin/env bash
# expect: sg:curl-without-fail
curl -s -o f https://example.com/f || exit
