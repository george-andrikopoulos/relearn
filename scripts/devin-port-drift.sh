#!/usr/bin/env bash
# devin-port-drift.sh — has the relearn skill or its Devin port changed since
# somebody last read the two side by side?
#
#   bash scripts/devin-port-drift.sh               # 0 neither changed / 1 one did, named /
#                                                  # 2 could not check / 3 no skill here: UNCHECKED
#   bash scripts/devin-port-drift.sh --print       # the table with today's hashes, to stdout
#   bash scripts/devin-port-drift.sh --self-test   # every verdict on small texts
#
# `devin-pack/` is a port by hand of the `relearn` skill, which is not in this
# repository. RELEARN_LOOP_SKILL names the skill, ~/.claude/skills/relearn/SKILL.md
# without it; set to nothing, it says that the skill here is not the one ported.
#
# The table, tests/devin-port.tsv, pairs the sections of both, with a hash of each
# side as it was when the pair was last read, and what was found: `same`,
# `adapted` (another platform, the same meaning) or `differs`. This compares
# hashes. It cannot judge meaning, so a `differs` is printed and fails nothing,
# and a changed side fails until somebody has read the pair again:
#
#   1. read both sections, and change the port if it should follow;
#   2. correct the pair's word and note in the table;
#   3. --print > new.tsv, read the diff, and put it in the table's place.
#
# The table holds headings and hashes, never the skill's text.

set -uo pipefail
export LC_ALL=C

root=$(cd "$(dirname "$0")/.." && pwd) || exit 2
SKILL=${RELEARN_LOOP_SKILL-${HOME-}/.claude/skills/relearn/SKILL.md}
PORT=$root/devin-pack
TABLE=$root/tests/devin-port.tsv
TOP='(before the first heading)'

cannot() { echo "[devin-port-drift] could not check: $1" >&2; exit 2; }
command -v git > /dev/null || cannot "git is missing"
tmp=$(mktemp -d) && [ -d "$tmp" ] || cannot "no scratch directory"
trap 'rm -rf -- "${tmp:?}"' EXIT

# index <file> <its name in the table>: a line for each section, `name TAB heading
# TAB hash`. A section ends at the next heading of any level outside a code
# fence. Carriage returns and trailing blank lines are not part of it.
index() {
    local dir
    dir=$(mktemp -d "$tmp/sections.XXXXXX") || return 1
    awk -v dir="$dir" -v top="$TOP" '
        function begin(name) {
            if (n) close(dir "/" n)
            n++; blank = 0
            print name > (dir "/names")
            print n > (dir "/numbers")
        }
        { sub(/\r$/, "") }
        /^(```|~~~)/ { fenced = !fenced }
        !fenced && /^#+ / { begin($0) }
        /^[ \t]*$/ { blank++; next }
        {
            if (!n) begin(top)
            for (; blank > 0; blank--) print "" > (dir "/" n)
            print > (dir "/" n)
        }
    ' "$1" || return 1
    [ -s "$dir/names" ] || return 1
    [ -z "$(sort "$dir/names" | uniq -d)" ] || { echo "two sections of $2 have one heading" >&2; return 1; }
    (cd "$dir" && git hash-object --no-filters --stdin-paths < numbers > hashes) || return 1
    paste "$dir/names" "$dir/hashes" | awk -v file="$2" '{ print file "\t" $0 }'
}

compare() { # <check|print>: prints, and returns the verdict
    local file name with_skill=1
    [ -f "$TABLE" ] || cannot "no table at $TABLE"
    : > "$tmp/index"
    if [ -z "$SKILL" ] || [ ! -e "$SKILL" ]; then
        with_skill=0
        [ "$1" = check ] || cannot "--print needs the skill, and it is not here"
    else
        index "$SKILL" skill >> "$tmp/index" || cannot "the skill's sections cannot be read"
    fi
    (cd "$PORT" && find . -name '*.md' ! -path ./README.md | sort) > "$tmp/files" || cannot "no port at $PORT"
    [ -s "$tmp/files" ] || cannot "the port has no text"
    while IFS= read -r file; do
        name=${file#./}
        index "$PORT/$name" "$name" >> "$tmp/index" || cannot "the sections of $name cannot be read"
    done < "$tmp/files"

    awk -F '\t' -v mode="$1" -v with_skill="$with_skill" '
        # One side of a row: the hash to print, and a finding if it moved.
        function side(file, heading, hash,    key) {
            if (file == "-") return "-"
            key = file SUBSEP heading
            paired[key] = 1
            if (file == "skill" && !with_skill) return hash
            if (!(key in now)) { found("is in the table and not in the text", file, heading); return hash }
            if (now[key] != hash) found("changed since the pair was last read", file, heading)
            return now[key]
        }
        function found(what, file, heading) {
            if (told[file, heading]++) return
            changed = 1
            if (mode == "check") print "CHANGED: " file ", " heading ": " what
        }
        FILENAME == ARGV[1] { now[$1 SUBSEP $2] = $3; order[++n] = $1 SUBSEP $2; next }
        /^#/ || $0 == "" { if (mode == "print") print; next }
        NF != 7 || $1 !~ /^(same|adapted|differs)$/ {
            print "the table'"'"'s line " FNR " is not a pair" > "/dev/stderr"; broken = 1; exit
        }
        {
            rows++
            a = side($2 == "-" ? "-" : "skill", $2, $3)
            b = side($4, $5, $6)
            if (mode == "print") print $1 "\t" $2 "\t" a "\t" $4 "\t" $5 "\t" b "\t" $7
            else if ($1 == "differs") print "known to differ: " $2 " / " $4 ", " $5 ": " $7
        }
        END {
            if (broken || !rows) exit 2
            for (i = 1; i <= n; i++) if (!(order[i] in paired)) {
                split(order[i], part, SUBSEP)
                found("is in no pair", part[1], part[2])
                if (mode == "print") print "UNPAIRED: " part[1] ", " part[2] > "/dev/stderr"
            }
            exit (mode == "check" && changed)
        }
    ' "$tmp/index" "$TABLE"
    case $? in
        0) ;;
        1) echo "Read the pair again: the steps are at the top of scripts/devin-port-drift.sh."; return 1 ;;
        *) cannot "the table cannot be read" ;;
    esac
    [ "$with_skill" -eq 1 ] || return 3
}

self_test() {
    local bad=0 self=$root/scripts/devin-port-drift.sh fixture=$tmp/fixture rc
    mkdir -p "$fixture/port/skills" || cannot "no scratch directory"
    printf 'top\n\n# One\n\nfirst\n\n```\n# not a heading\n```\n\n## Two\nsecond\n' > "$fixture/skill.md"
    printf '# Eins\nfirst\n' > "$fixture/port/AGENTS.md"
    printf '# Zwei\nsecond\n' > "$fixture/port/skills/two.md"
    printf 'read by nobody\n' > "$fixture/port/README.md"
    {
        printf '# relation\tskill\thash\tport file\theading\thash\tnote\n'
        printf 'adapted\t%s\t?\t-\t-\t-\t-\n' "$TOP"
        printf 'same\t# One\t?\tAGENTS.md\t# Eins\t?\t-\n'
        printf 'differs\t## Two\t?\tskills/two.md\t# Zwei\t?\tthe second is not the first\n'
    } > "$fixture/unread.tsv"
    # ask <expected exit> <text it must print, or -> <case>
    ask() {
        SKILL=$skill PORT=$port TABLE=$table compare check > "$tmp/said" 2>&1
        rc=$?
        if [ "$rc" -ne "$1" ] || { [ "$2" != - ] && ! grep -qF -- "$2" "$tmp/said"; }; then
            echo "FAIL: $3: exit $rc, wanted $1:"
            sed 's/^/    /' "$tmp/said"
            bad=1
        fi
    }
    fresh() {
        rm -rf -- "${tmp:?}/case" && cp -r "$fixture" "$tmp/case" || cannot "no scratch copy"
        skill=$tmp/case/skill.md port=$tmp/case/port table=$tmp/case/pairs.tsv
        (SKILL=$skill PORT=$port TABLE=$tmp/case/unread.tsv; compare print) > "$table" || bad=1
    }
    local skill port table
    fresh; ask 0 "known to differ: ## Two" "both as they were read"
    fresh; sed 's/$/\r/' "$fixture/skill.md" > "$skill"; ask 0 - "a skill with Windows line endings"
    fresh; echo more >> "$skill"; ask 1 "skill, ## Two: changed" "a skill that changed"
    fresh; echo more >> "$port/AGENTS.md"; ask 1 "AGENTS.md, # Eins: changed" "a port that changed"
    fresh; printf '\n## Three\nthird\n' >> "$skill"; ask 1 "## Three: is in no pair" "a new section"
    fresh; printf '# Neu\nx\n' > "$port/skills/new.md"; ask 1 "# Neu: is in no pair" "a new file"
    fresh; printf 'top\n' > "$skill"; ask 1 "# One: is in the table and not in the text" "a section that went"
    fresh; rm -f -- "$skill"; ask 3 - "no skill on this machine"
    fresh; skill=""; ask 3 - "a skill said to be another"
    fresh; skill=""; echo more >> "$port/AGENTS.md"; ask 1 "# Eins: changed" "a port that changed, and no skill"
    # These end the script, so each gets a shell of its own.
    fresh; : > "$skill"
    (SKILL=$skill PORT=$port TABLE=$table; compare check) > /dev/null 2>&1
    [ $? -eq 2 ] || { echo "FAIL: an empty skill is read as one"; bad=1; }
    fresh; sed 's/^same/alike/' "$table" > "$table.new" && mv "$table.new" "$table"
    (SKILL=$skill PORT=$port TABLE=$table; compare check) > /dev/null 2>&1
    [ $? -eq 2 ] || { echo "FAIL: a table with a word of its own is read"; bad=1; }
    [ -f "$self" ] && [ "$bad" -eq 0 ] || return 1
    echo "devin-port-drift self-test ok: a change on either side is named, and no skill is not a pass."
}

case "${1-}" in
    "") compare check; rc=$? ;;
    --print) compare print; rc=$? ;;
    --self-test) self_test; rc=$? ;;
    *) cannot "unknown argument $1" ;;
esac
case "$rc:${1-}" in
    0:) echo "devin-port-drift ok: the skill and the port are as they were when last read side by side." ;;
    3:) echo "UNCHECKED, not a pass: the port is as it was last read, and there is no relearn skill here to compare." ;;
esac
exit "$rc"
