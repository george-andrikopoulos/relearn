#!/usr/bin/env bash
# [R:wired-artifact], [R:guarantee-needs-a-reader]: a public Rust type or function that the tests use and the
# program does not. Its tests are green, and the feature is not connected to anything.
# For a program or a workspace of programs. In a published library the users are elsewhere, so do not run it there.
# Other languages have a tool: Go `deadcode ./...` (golang.org/x/tools), which does not count tests;
# TypeScript `knip --production`.
# Usage: only-tests-use-it.sh [PATHSPEC ...]      (default: *.rs)
# 0 clean / 1 a finding / 2 could not check. Accept one on the line above its definition:
#   // unwired: who will use it, and when
# It goes by name: two things with one name hide each other. A use that is itself unused counts as a use.
set -u
[ $# -gt 0 ] || set -- '*.rs'
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
command -v perl >/dev/null || { echo "cannot check: perl is missing" >&2; exit 2; }
[ -n "$(git ls-files -- "$@" | head -1)" ] || { echo "cannot check: no Rust source" >&2; exit 2; }
git ls-files -z -- "$@" | perl -0 -ne '
  chomp; my $f = $_; my ($end, $test) = (undef, $f =~ m{(^|/)([^/]*[-_])?(tests?|testing|testutils?|test[-_]\w+|bench(es)?|examples|fuzz)(/|\.rs$)} ? 1 : 0);
  open my $h, "<", $f or next; local $/ = "\n"; my ($t, $own, $depth, $n, $cfg, $ok, $cont) = ($test, "", 0, 0, 0, 0, 0);
  while (my $l = <$h>) {
    $n++; $l =~ s/\r//;
    if ($l =~ m{^\s*//}) { $ok = 1 if $l =~ /unwired: *\S/; next }
    $l =~ s{\s//.*}{}; $l =~ s/"(\\.|[^"\\])*"/""/g;
    if ($l =~ /^\s*#\[cfg\((all\()?test/) { $cfg = 1; next }
    # A test module ends at the brace that stands under its first word.
    if ($cfg && $l =~ /^(\s*)(pub(\([a-z]+\))? )?(mod|fn|impl|async fn)\b.*\{\s*$/) { ($t, $end) = (1, $1) unless $t }
    if (defined $end && $l =~ /^$end\}/) { ($t, $end) = ($test, undef); next }
    my $only = $cfg; $cfg = 0 unless $l =~ /^\s*#\[/;
    if ($cont || $l =~ /^\s*(pub(\([a-z]+\))? )?use /) { $cont = $l !~ /;/; next }  # an import is not a use
    if (!$t && !$only && $l =~ /^(?:pub|pub\(crate\)) (?:async |const |unsafe )*(struct|enum|fn|trait|union) (\w+)/) {
      push @{$def{$2}}, "$f:$n" unless $ok; $l =~ s/\b$2\b//; }
    $ok = 0 unless $l =~ /^\s*(#\[|$)/;
    $own = $1 if $l =~ /^impl\b.*?(\w+)(<[^{]*>)?\s*(where.*)?\{?\s*$/;
    $own = "" if $l =~ /^\}/;
    for my $w ($l =~ /\b(\w{3,})\b/g) { if ($t) { $intest{$w} = 1 } elsif ($w ne $own) { $used{$w} = 1 } }
  }
  END { for (sort keys %def) { next if $used{$_} || !$intest{$_} || $_ eq "main" || @{$def{$_}} > 1;
      print "$def{$_}[0]: only tests use $_\n"; $bad = 1 } exit($bad ? 1 : 0) }'
rc=("${PIPESTATUS[@]}"); [ "${rc[1]}" -le 1 ] || exit 2
exit "${rc[1]}"
