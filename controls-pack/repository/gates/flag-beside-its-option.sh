#!/usr/bin/env bash
# [R:make-illegal-states-unrepresentable]: a struct holds a flag and the value that the flag is about, as in
# `has_error: bool` beside `error: Option<String>`. The two can disagree. Drop the flag, or make an enum.
# Usage: flag-beside-its-option.sh [PATHSPEC ...]     reads tracked .rs, .go, .ts and .tsx files
# 0 clean / 1 a finding / 2 could not check. `both: why` in the struct accepts it.
set -u
command -v perl >/dev/null || { echo "cannot check: no perl" >&2; exit 2; }
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
[ $# -gt 0 ] || set -- '*.rs' '*.go' '*.ts' '*.tsx'
git ls-files -z -- "$@" | perl -0 -ne '
  chomp; my $f = $_; open(my $h, "<", $f) or next; local $/; my $t = <$h>; close $h; next unless defined $t;
  while ($t =~ /^[ \t]*(?:pub(?:\([^)]*\))?\s+|export\s+)*(?:struct\s+(\w+)[^{;()]*|type\s+(\w+)(?:\[[^\]]*\])?\s+struct\s*|(?:interface|class)\s+(\w+)[^{;]*|type\s+(\w+)[^={;]*=\s*)(\{(?:[^{}]|\{[^{}]*\})*\})/gm) {
    my ($name, $body, $at) = ($1 // $2 // $3 // $4, $5, $-[0]); next if $body =~ /\bboth: *\S/;
    my %maybe; my $flat = $body;
    $maybe{lc($1 =~ s/_//gr)} = $1 while $flat =~ /(?<=[{,;\n])\s*(?:pub(?:\([^)]*\))?\s+|readonly\s+|private\s+)*(\w+)\s*(?::\s*Option<|\?:|:[^;,\n]*\|\s*(?:null|undefined)|\s\*[\w.]+)/g;
    while ($flat =~ /[{,;\n]\s*(?:pub(?:\([^)]*\))?\s+|readonly\s+|private\s+)*((?:has|is|with)_?(\w+?)|(\w+?)_?(?:set|present|valid|exists|defined))(?:\s*:\s*bool(?:ean)?\b|\s+bool\b)/ig) {
      my ($flag, $about) = ($1, lc(($2 // $3) =~ s/_//gr)); next unless exists $maybe{$about};
      my $line = 1 + (substr($t, 0, $at) =~ tr/\n//); print "$f:$line: $name holds $flag beside $maybe{$about}, and they can disagree\n"; $bad = 1 } }
  END { $? = $bad ? 1 : 0 }'
