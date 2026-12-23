#!/usr/bin/env bash
# Run every case. hit must be reported on the marked line with the named id, or fail with the named text; clean must be
# silent under the whole configuration. 0 all as named / 1 a disagreement / 2 a tool is missing.
# Usage: run.sh [tag ...]   JDK from PATH, jars from $CONTROLS_JAVA_LIB (see install.sh).
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); lib=${CONTROLS_JAVA_LIB:-$here/.lib}
miss() { echo "UNCHECKED: $1" >&2; exit 2; }
command -v javac >/dev/null || miss "no javac on PATH"
want=$(awk -F'\t' '$1 == "jdk" { print $2 }' "$here/tools.txt")
[[ $(javac -version 2>&1) == "javac $want."* || $(javac -version 2>&1) == "javac $want" ]] || miss "JDK $want is pinned, this is $(javac -version 2>&1)"
while IFS=$'\t' read -r sha _ path; do
  case $sha in '#'* | jdk | '') continue ;; esac
  [ -f "$lib/${path##*/}" ] || miss "${path##*/} is not in the jar folder; run install.sh"
done < "$here/tools.txt"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
native() { if command -v cygpath >/dev/null; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
sep=:; command -v cygpath >/dev/null && sep=';'
cp_of() { # the jars of the named groups
  awk -F'\t' -v g=" $* " -v l="$(native "$lib")" -v s="$sep" 'NF == 3 { n = split($2, a, ","); for (i = 1; i <= n; i++) if (index(g, " " a[i] " ")) { m = split($3, p, "/"); printf "%s%s/%s", (c++ ? s : ""), l, p[m]; next } }' "$here/tools.txt"
}
T=$(native "$tmp"); EP=$(cp_of ep); ALL=$(cp_of ann jct hdr jol jq jcs jmh arch)
opens=(); for p in api file main model parser processing tree util; do opens+=("-J--add-exports=jdk.compiler/com.sun.tools.javac.$p=ALL-UNNAMED"); done
for p in code comp; do opens+=("-J--add-opens=jdk.compiler/com.sun.tools.javac.$p=ALL-UNNAMED"); done
flags=$(sed 's/#.*//' "$here/errorprone.flags" | tr -s '\n ' ' ')
ep() { javac "${opens[@]}" -proc:none -XDcompilePolicy=simple --should-stop=ifError=FLOW -Xmaxerrs 9999 -processorpath "$EP$sep$T/checks" "-Xplugin:ErrorProne -XepDisableAllChecks $flags" "$@"; }

# The checks, the library, the test helpers. The library is held to its own configuration.
exports=(); for p in code tree util; do exports+=(--add-exports "jdk.compiler/com.sun.tools.javac.$p=ALL-UNNAMED"); done
javac "${exports[@]}" -proc:none -cp "$EP" -d "$tmp/checks" "$here"/checks/controls/checks/*.java > "$tmp/build" 2>&1 || { cat "$tmp/build"; miss "the checks do not compile"; }
cp -r "$here/checks/META-INF" "$tmp/checks/"
mkdir -p "$tmp/lib" "$tmp/marked/controls/jctools"
echo '@org.jspecify.annotations.NullMarked package controls;' > "$tmp/marked/controls/package-info.java"
echo '@org.jspecify.annotations.NullMarked package controls.jctools;' > "$tmp/marked/controls/jctools/package-info.java"
bad=0
ep -d "$tmp/lib" -cp "$ALL" "$here"/lib/controls/*.java "$here"/lib/controls/jctools/*.java "$tmp"/marked/controls/package-info.java "$tmp"/marked/controls/jctools/package-info.java > "$tmp/libout" 2>&1 || { echo "FAIL lib/ breaks its own configuration"; grep 'error' "$tmp/libout" | tr '\\' '/' | sed 's/^.*lib.controls/  lib\/controls/'; exit 1; }
javac -proc:none -d "$tmp/lib" -cp "$ALL$sep$T/lib" "$here"/testlib/controls/*.java > "$tmp/libout" 2>&1 || { cat "$tmp/libout"; miss "testlib does not compile"; }
CP="$T/lib$sep$ALL"

# Lay the cases out: one package for each, on the first line, so the line numbers stay.
[ $# -gt 0 ] || set -- $(ls "$here/cases")
for tag; do for f in "$here/cases/$tag"/*.java; do
  b=${f##*/}; side=${b%%.*}; ctl=${b#*.}; ctl=${ctl%.java}; pkg=${side}_${tag//-/_}; d=$tmp/$ctl/$side/$pkg; mkdir -p "$d"
  name=$(sed -nE 's/^public (final |abstract )*class ([A-Za-z]+).*/\2/p' "$f" | head -1)
  { printf 'package %s; ' "$pkg"; cat "$f"; } > "$d/${name:-Main}.java"
  [ "$ctl" = errorprone ] && echo "@org.jspecify.annotations.NullMarked package $pkg;" > "$d/package-info.java"
done; done

report() { # verdict tag control detail
  printf '%-4s %-55s %-10s %s\n' "$1" "$2" "$3" "$4" >> "$tmp/verdicts"; [ "$1" = ok ] || bad=1; }

# Lines "package:line id" that a tool printed, compared with the marks.
judge() { # control, file with found lines for hit, file with raw output for clean
  local ctl=$1 d tag n miss_ f
  for d in "$tmp/$ctl"/hit/*/; do
    tag=${d%/}; tag=${tag##*/hit_}; f=$(ls "$d"*.java | grep -v package-info); n=0; miss_=
    while IFS=$'\t' read -r line id; do n=$((n + 1)); grep -qF "hit_$tag:$line $id" "$2" || miss_+=" line $line: $id"; done < <(marks "$ctl" "$f")
    tag=${tag//_/-}
    if [ "$n" = 0 ]; then report FAIL "$tag" "$ctl" "hit has no mark"; elif [ -n "$miss_" ]; then report FAIL "$tag" "$ctl" "hit not reported:$miss_"
    elif grep -F "clean_${tag//-/_}" "$3" > "$tmp/noise"; then report FAIL "$tag" "$ctl" "clean is reported: $(head -1 "$tmp/noise" | cut -c1-300)"
    elif [ ! -d "$tmp/$ctl/clean/clean_${tag//-/_}" ]; then report FAIL "$tag" "$ctl" "no clean case"
    else report ok "$tag" "$ctl" "$n marks reported, clean silent"; fi
  done; }
marks() { awk -v whole="$([ "$1" = ecj ] && echo 1)" 'i = index($0, "// expect: ") { t = substr($0, i + 11); sub(/[ \t\r]+$/, "", t); if (whole) { print NR "\t" t; next } n = split(t, a, " "); for (k = 1; k <= n; k++) print NR "\t" a[k] }' "$2"; }
norm() { tr '\\' '/' | sed -nE "s#^.*/((hit|clean)_[a-z0-9_]+)/[A-Za-z]+\.java:([0-9]+):([0-9]+:)? *(.*)\$#\1:\3 \5#p"; }

if [ -d "$tmp/errorprone" ]; then
  for side in hit clean; do ep -d "$tmp/out-ep-$side" -cp "$CP" $(find "$T/errorprone/$side" -name '*.java') > "$tmp/ep.$side" 2>&1; done
  norm < "$tmp/ep.hit" | sed -nE 's/^([^ ]+) error: \[([A-Za-z]+)\].*/\1 \2/p' > "$tmp/ep.found"
  grep -qE 'exception has occurred|InvalidCommandLine|ServiceConfigurationError' "$tmp/ep.hit" "$tmp/ep.clean" && { head -20 "$tmp/ep.clean"; miss "Error Prone did not run"; }
  # An error without a check name is a case that does not compile, and it silences the checks for every other case.
  if grep -E 'error: [^[]' "$tmp/ep.hit" "$tmp/ep.clean" > "$tmp/broken"; then report FAIL "(all)" errorprone "a case does not compile: $(head -1 "$tmp/broken" | sed 's#.*[/\\]##')"; fi
  norm < "$tmp/ep.clean" > "$tmp/ep.cleanlines"; judge errorprone "$tmp/ep.found" "$tmp/ep.cleanlines"
fi
if [ -d "$tmp/javac" ]; then
  : > "$tmp/jc.hit"; : > "$tmp/jc.clean"
  sed '/^#/d' "$here/javac.flags" > "$tmp/javac.flags"
  for f in $(find "$T/javac" -name '*.java'); do s=hit; case $f in */clean/*) s=clean ;; esac
    javac -XDrawDiagnostics -proc:none "@$T/javac.flags" -d "$tmp/out-javac" -cp "$CP" "$f" 2>&1 | grep -E '^[A-Za-z]+\.java:' | sed -E "s#^[^:]+:([0-9]+):[0-9]+: ([^ :]+).*#$(basename "$(dirname "$f")"):\1 \2#" >> "$tmp/jc.$s"; done
  judge javac "$tmp/jc.hit" "$tmp/jc.clean"
fi
if [ -d "$tmp/ecj" ]; then
  ecj=$(cp_of ecj | tr "$sep" '\n' | grep '/ecj-')
  for side in hit clean; do java -jar "$ecj" --release "$want" -d none -proc:none -properties "$(native "$here/ecj.prefs")" -cp "$CP" -Xemacs $(find "$T/ecj/$side" -name '*.java') > "$tmp/ecj.$side" 2>&1; done
  # A mark is a part of the message: put "file:line " before each message and let grep -F look for the pair.
  tr '\\' '/' < "$tmp/ecj.hit" | grep 'error: ' | norm > "$tmp/ecj.msgs"; : > "$tmp/ecj.found"
  for f in "$tmp"/ecj/hit/*/*.java; do p=$(basename "$(dirname "$f")"); while IFS=$'\t' read -r l id; do grep "^$p:$l " "$tmp/ecj.msgs" | grep -qF "$id" && echo "$p:$l $id" >> "$tmp/ecj.found"; done < <(marks ecj "$f"); done
  grep 'error: ' "$tmp/ecj.clean" > "$tmp/ecj.noise"; judge ecj "$tmp/ecj.found" "$tmp/ecj.noise"
fi
if [ -d "$tmp/spotbugs" ]; then
  javac -g -proc:none -d "$tmp/out-sb" -cp "$CP" $(find "$T/spotbugs" -name '*.java') || miss "the spotbugs cases do not compile"
  java -cp "$(cp_of sb)" edu.umd.cs.findbugs.LaunchAppropriateUI -textui -effort:max -low -longBugCodes -include "$(native "$here/spotbugs-include.xml")" -auxclasspath "$CP" "$T/out-sb" > "$tmp/sb.out" 2>"$tmp/sb.err" || { cat "$tmp/sb.err"; miss "SpotBugs did not run"; }
  awk 'match($0, /(hit|clean)_[a-z0-9_]+/) { p = substr($0, RSTART, RLENGTH); if (match($0, /\[lines? [0-9]+/)) { l = substr($0, RSTART, RLENGTH); sub(/.* /, "", l); print p ":" l " " $3 } }' "$tmp/sb.out" > "$tmp/sb.found"
  judge spotbugs "$tmp/sb.found" "$tmp/sb.out"
fi

# Cases that run. A hit must fail and say why; a clean one must pass.
verdict() { # tag control side exit file
  local why; why=$(sed -nE 's#^.*// fails-with: (.*)$#\1#p' "$6" | tr -d '\r' | head -1)
  if [ "$3" = clean ]; then [ "$4" = 0 ] && return 0; echo "clean fails: $(grep -m1 -E 'Error|Exception|FAIL' "$5" | cut -c1-200)"; return 1; fi
  [ "$4" != 0 ] || { echo "hit passes"; return 1; }; [ -n "$why" ] && grep -qF -- "$why" "$5" && return 0; echo "hit fails for another reason: $(head -3 "$5" | tr '\n' ' ' | cut -c1-300)"; return 1; }
for ctl in main recorded archunit jqwik jcstress; do [ -d "$tmp/$ctl" ] || continue
  # One javac for all cases of a kind; the package keeps them apart. jcstress writes its harness with a processor.
  o=$tmp/run-$ctl; mkdir -p "$o"; proc=-proc:none; [ $ctl = jcstress ] && proc=-proc:full
  javac $proc -d "$o" -cp "$CP" $(find "$T/$ctl" -name '*.java') > "$o.txt" 2>&1 || { report FAIL "(all)" $ctl "a case does not compile: $(grep -m1 'error' "$o.txt" | sed 's#.*[/\\]##')"; continue; }
  for d in "$tmp/$ctl"/hit/*/; do t=${d%/}; t=${t##*/hit_}; tag=${t//_/-}; say=
    for side in hit clean; do
      src=$(ls "$tmp/$ctl/$side/${side}_$t"/*.java) || { say="no $side case"; break; }; out=$o-$side-$t.txt
      jvm=$(sed -nE 's#^.*// jvm: (.*)$#\1#p' "$src" | tr -d '\r'); here_cp="$(native "$o")$sep$CP"
      case $ctl in
        main | recorded | archunit) (cd "$o" && java $jvm --enable-native-access=ALL-UNNAMED -Djdk.attach.allowAttachSelf=true -XX:+EnableDynamicAgentLoading -cp "$here_cp" "${side}_$t.Main") > "$out" 2>&1 ;;
        jqwik) (cd "$o" && java -cp "$here_cp" org.junit.platform.console.ConsoleLauncher execute --select-package "${side}_$t" --include-classname '.*' --details=tree --disable-banner) > "$out" 2>&1 ;;
        jcstress) (cd "$o" && java -cp "$here_cp" org.openjdk.jcstress.Main -t "^${side}_$t[.]" -iters 1 -time 200 -sc false -fsm 1 -f 1 -c 2 -v -r "$(native "$o")") > "$out" 2>&1 ;;
      esac
      say=$(verdict "$tag" $ctl $side $? "$out" "$src") || break; say=
    done
    if [ -z "$say" ]; then report ok "$tag" $ctl "hit fails as named, clean passes"; else report FAIL "$tag" $ctl "$say"; fi
  done; done

sort -k2,2 -k3,3 "$tmp/verdicts"
echo "$(grep -c '^ok' "$tmp/verdicts") ok, $(grep -vc '^ok' "$tmp/verdicts") disagree, $(awk '{ print $2 }' "$tmp/verdicts" | sort -u | wc -l) tags"
[ -n "${KEEP:-}" ] && { rm -rf "$KEEP"; cp -r "$tmp" "$KEEP"; }
exit "$bad"
