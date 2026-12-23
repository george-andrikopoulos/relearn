#!/usr/bin/env bash
# [R:one-home-per-rule]: a hand-written list of the files of a folder, beside the folder. Every entry in it is right,
# so nothing contradicts it when it is short; only a reader who counts the folder can see that it is.
# It finds 6 or more lines, one after the other, that each name another file of the same folder, and reports
# the files of that folder that the text does not name anywhere.
# Usage: list-is-the-whole-folder.sh [FOLDER ...]
#   without arguments: every folder of this repository with 6 or more tracked files of one extension, and only
#     lists that name at least 7 of 10 of them, because a shorter one is mostly a choice
#   with folders: only those, and every list. They may lie in another repository: this one is searched.
# 0 clean / 1 a finding / 2 could not check. Accept one on a line of the list, or on the line above it:
#   partial-list: which ones belong here, and why
# Better than this gate: generate the list, or read the folder where the list is needed.
set -u
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || { echo "cannot check: not a git checkout" >&2; exit 2; }
command -v perl >/dev/null || { echo "cannot check: perl is missing" >&2; exit 2; }
for d in "$@"; do [ -d "$d" ] || { echo "cannot check: no folder $d" >&2; exit 2; }; done
{ if [ $# -gt 0 ]; then for d in "$@"; do for f in "${d%/}"/*; do [ -f "$f" ] && printf 'F%s\0' "$f"; done; done
  else git ls-files | sed 's/^/F/' | tr '\n' '\0'; fi
  git ls-files -- '*.md' '*.sh' '*.py' '*.js' '*.mjs' '*.ts' '*.rs' '*.go' '*.toml' '*.yml' '*.yaml' '*.json' '*.tsv' '*.txt' '*akefile' \
    ':!*CHANGELOG*' ':!*lock*' ':!*.min.*' ':!*baseline*' | sed 's/^/T/' | tr '\n' '\0'; } | SHARE=$([ $# -gt 0 ] && echo 0 || echo 0.7) perl -0 -ne '
  chomp; my $k = substr($_, 0, 1, "");
  if ($k eq "T") { push @text, $_; next }
  my ($d, $s, $e) = m{^(.*)/([^/]+?)\.(\w+)$} or next;
  next if length $s < 5 || $s =~ /[._-](spec|test|mock|stories)$|\.d$/ || $s =~ /^(index|README|config|types|utils|tests?|main|setup|package|__init__)$/i;
  $in{"$d/*.$e"}{$s} = 1;
  END { $/ = "\n"; $bad = 0;
    for my $g (keys %in) { if (keys %{$in{$g}} < 6) { delete $in{$g} } else { push @{$of{$_}}, $g for keys %{$in{$g}} } }
    for my $f (@text) { next if -s $f > 400000; open my $h, "<", $f or next; my (%run, $n, $ok); my $all = join "", <$h>; my $prev = "";
      for my $l (split /\n/, $all) { $n++; my %seen;
        $l = "" if $l =~ /^\s*(import|from|use|export|pub use|pub mod|mod|require|\}) ?|\bimport\b.*\bfrom\b|\brequire\(/; # an import is no list
        # The first name on the line is the entry; what follows describes it.
        my @w = $l =~ /([A-Za-z0-9][A-Za-z0-9_.-]{3,}[A-Za-z0-9])/g; my $w;
        for (@w) { (my $x = $_) =~ s/\.(\w{1,5})$//; for my $c ($_, $x) { if ($of{$c}) { $w = $c; last } } last if $w }
        if ($w) { $seen{$_} = 1 for @{$of{$w}} }
        $ok = $n if $l =~ /partial-list: *\S/;
        for my $g (keys %run) { next if $seen{$g}; my $r = $run{$g}; if ($n - $r->{last} > 1) { done($f, $g, $r, \$all); delete $run{$g} } }
        for my $g (keys %seen) { my $r = $run{$g} ||= { at => $n, names => {}, ok => (defined $ok && $n - $ok <= 1) };
          $r->{names}{$w} = 1; $r->{last} = $n; $r->{ok} = 1 if defined $ok && $ok == $n } }
      done($f, $_, $run{$_}, \$all) for keys %run }
    exit $bad }
  sub done { my ($f, $g, $r, $all) = @_; my $k = keys %{$r->{names}}; my $n = keys %{$in{$g}};
    return if $k < 6 || $k < $ENV{SHARE} * $n || $r->{ok}; (my $dir = $g) =~ s{/\*\..*}{}; return if index("$f", "$dir/") == 0;
    my @miss = grep { $$all !~ /(?<![\w-])\Q$_\E(?![\w-])/ } sort keys %{$in{$g}}; return unless @miss; return if $told{"$f $g"}++;
    printf "%s:%d: lists %d of the %d files %s, and not %s\n", $f, $r->{at}, $k, $n, $g, join(", ", @miss[0 .. ($#miss > 2 ? 2 : $#miss)]); $bad = 1 }'
rc=("${PIPESTATUS[@]}"); [ "${rc[1]}" -le 1 ] || exit 2
exit "${rc[1]}"
