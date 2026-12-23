#!/bin/sh
# expect: SC3010 SC3043 SC3040 sg:sh-runs-a-script
set -o pipefail
f() { local a=1; [[ $a = 1 ]] && sh deploy.sh; }
f
