#!/usr/bin/env bash
# R:a-rust-file-holds-more-than-rust. A rule set loads by file name, so what else a .rs file holds is written down once:
# CLAUDE.md (or AGENTS.md) names the set for each subject that the Rust source uses.
# Usage: subjects-are-named.sh [ROOT]    0 all named / 1 one is not / 2 no Rust file, or no CLAUDE.md
set -u
root=${1:-.}
named=$(cat "$root/CLAUDE.md" "$root/AGENTS.md" 2>/dev/null)
[ -n "$named" ] || { echo "UNCHECKED: no CLAUDE.md or AGENTS.md in $root" >&2; exit 2; }
found=0 bad=0
subject() { # rule set, pattern
  local at
  # the first line of code that shows it; a comment does not count
  at=$(find "$root" \( -name target -o -name .git -o -name node_modules \) -prune -o -type f -name '*.rs' \
    -exec grep -HnE -- "$2" {} + 2>/dev/null | grep -vE '^[^:]*:[0-9]+:[[:space:]]*//' | sort | head -1)
  [ -n "$at" ] || return 0
  grep -qE "(^|[^a-z-])$1([^a-z-]|\$)" <<<"$named" && return 0
  echo "$(cut -d: -f1,2 <<<"$at"): R:a-rust-file-holds-more-than-rust - CLAUDE.md does not name $1"
  bad=1
}
[ -n "$(find "$root" \( -name target -o -name .git \) -prune -o -type f -name '*.rs' -print -quit)" ] && found=1
[ $found = 1 ] || { echo "UNCHECKED: no Rust file in $root" >&2; exit 2; }
subject domain-sql '\b(sqlx|rusqlite|tokio_postgres|diesel|mysql_async)::'
subject domain-http-api '\b(axum|actix_web|rocket|warp|poem|tonic)::|\bhyper::(server|service)::'
subject domain-unsafe-rust '\bunsafe +(\{|fn |impl[ <]|extern )|\b(windows_sys|libc)::'
subject domain-iam '\b(jsonwebtoken|openidconnect|oauth2|webauthn_rs|argon2|openid|ldap3)::'
subject domain-html '\b(askama|maud|minijinja|tera|leptos|yew|dioxus)::'
subject domain-ebpf '\b(aya|aya_ebpf|aya_bpf|libbpf_rs)::'
subject domain-kernel-module '^[[:space:]]*(use +)?kernel::|^[[:space:]]*module! *\{'
subject domain-pyo3 '\bpyo3::'
subject domain-tokio '\btokio::'
exit $bad
