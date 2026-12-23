#!/usr/bin/env bash
# [R:case-collision]: two tracked paths, or two folders on the way to them, that are one name on a file system
# which ignores case or normalises Unicode. It reads the index, so it works on any machine.
# Usage: names-differ-by-more-than-case.sh       0 clean / 1 a finding / 2 could not check
set -u
command -v perl >/dev/null || { echo "cannot check: no perl" >&2; exit 2; }
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
git ls-files -z --full-name -- ':/' | perl -0 -CSD -Mfeature=fc -MUnicode::Normalize -ne '
  chomp; my $p = "";
  for my $part (split m{/}) {
    $p = length $p ? "$p/$part" : $part; my $k = NFC(fc(NFD($p)));
    if (!exists $seen{$k}) { $seen{$k} = $p }
    elsif ($seen{$k} ne $p && !$told{"$k/$p"}++) { print "$seen{$k} and $p are one name on some file systems\n"; $bad = 1 } }
  END { $? = $bad ? 1 : 0 }'
