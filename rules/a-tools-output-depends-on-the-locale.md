+++
tag = "R:a-tools-output-depends-on-the-locale"
title = "Set `LC_ALL=C` on a command whose output, order or character classes the script depends on"
error_class = "Parsing the words of an error message, a date, a decimal number, a sorted list or a range such as `[a-z]` as if every machine ran in English, so the script works for its author and fails for a user with another language"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits acme.sh 534a1714; testssl.sh da436e7; bats-core 3d638a9, befdb35; nvm 93da659; dkms 808ff52; pyenv d51999ad; ohmyzsh 146461f7 -- read 2026-12-23"
status = { kind = "partial", by = "lint:sg:locale-shaped-output + pack-test:test:under-locales.sh", uncovered = "`sort`, ranges such as `[a-z]`, and the text of an error message", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Five projects had fixed it, and two a nearby case. Every result in the example was printed on Ubuntu 24.04 with bash 5.2 or 3.2.57 and glibc locales built for the test."
+++

```bash
date +'%a %b'                       # Thu Dec, or Do Dez in German
printf 'b\nA\na\nB\n' | sort        # A B a b under C, a A b B in en_US.UTF-8
printf '%.1f' 1.5                   # 1.5: invalid number in German
case I in [a-z]) echo yes; esac     # yes in bash 3.2 under en_US.UTF-8

LC_ALL=C date +'%a %b'
```

* **`LC_ALL=C`, not `LANG=C`.** `LC_ALL` in the user's environment beats `LANG`. acme.sh sent German dates with
  `LANG=C` in front of the command.
* **Set it on the one command**, not for the whole script. In `C` the text `é` has two characters, and messages
  for the user lose their language.
* **Prefer output made for programs** to a translated sentence: an exit status, `--porcelain`, `-z`, `date +%s`.
* **`sort`, `comm`, `join` and `uniq` in one pipeline need one order.** `comm` over a list that was sorted in
  another locale gives wrong lines.
* **In a pattern that guards something, set `LC_ALL=C` first.** `[a-z]` can take in capitals, as in
  the bash 3.2 of macOS. `[[:lower:]]` and `[[:alnum:]]` take in `é` and `ж` under UTF-8, so
  they are for text and not for a guard.
* **Run the tests once under another language**: `LC_ALL=de_DE.UTF-8`, and `tr_TR.UTF-8` if you change case.

Failure-mode check: **what does this command print on a machine set to German?**

A `git` or `stat` that differs between systems is `[R:the-shebang-names-the-shell-it-needs]`.
