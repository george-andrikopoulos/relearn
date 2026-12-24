#!/bin/bash
# wire-plain.sh FILE...   A packed structure with a plain u16, u32 or u64 field.   0 none / 1 some / 2 could not read
# A structure is packed because its bytes leave the machine, or come from one. sparse checks only a field that says
# __be32 or __le32: on a plain one it is silent.      [R:a-field-from-the-wire-declares-its-byte-order]
# A header with ioctl numbers, or with abi in its name, is shared by two programs of one machine and is not read.
# After a structure that never leaves memory, write  /* wire-plain: memory only */
set -u; [ $# -gt 0 ] || { echo "usage: wire-plain.sh FILE..." >&2; exit 2; }
for f; do [ -r "$f" ] || { echo "wire-plain: cannot read $f" >&2; exit 2; }; done
perl -0777 -ne '
	next if $ARGV =~ m{abi[^/]*$|/uapi/} or /\b_IO[WR]+\s*\(/;
	while (/\bstruct\s+(__packed\s+|__attribute__\s*\(\(\s*(?:__)?packed(?:__)?\s*\)\)\s*)?(\w*)\s*(\{(?:[^{}]++|(?3))*\})([^;]*;[^\r\n]*)/g) {
		my ($first, $name, $body, $tail, $at) = ($1, $2, $3, $4, $-[3]);
		next unless $first or $tail =~ /packed/; next if $tail =~ /memory only/;
		$body =~ s{/\*.*?\*/|//[^\n]*}{my $c = $&; $c =~ s/[^\n]/ /g; $c}gse;
		while ($body =~ /[{;]\s*((?:__)?u(?:16|32|64)|uint(?:16|32|64)_t|unsigned (?:int|short|long)|int|short|long)\s+(\w+)/g) {
			my $line = 1 + (substr($_, 0, $at + $-[1]) =~ tr/\n//);
			print "$ARGV:$line: wire-plain: $2 of packed struct $name is a plain $1; declare it __le or __be\n"; $bad = 1;
		}
	} END { exit($bad ? 1 : 0) }' "$@"
