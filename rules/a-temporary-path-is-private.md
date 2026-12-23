+++
tag = "R:a-temporary-path-is-private"
title = "A path another user can guess is not a temporary file: use `mktemp`, and rename into place"
error_class = "Writing to a fixed name or `name.$$` in `/tmp`, or as root into a folder another user owns, so that user puts a symbolic link or a file there first and the script writes through it or runs what it finds"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits fzf dd60c50, cbc11e4, f7392a8; nvm cb7b66c, f39a6cb; pi-hole c1062f43; dkms 6bd8875 -- read 2026-12-23"
status = { kind = "partial", by = "lint:sg:guessable-tmp-path", uncovered = "a name built from parts, and root writing into a folder of another user", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, read to test the rules this library had written from documentation. Four projects had fixed it. In fzf the installer built Go sources from a fixed folder in /tmp, which another user could fill first. Reproduced: writing to my.1, a link somebody else had made, emptied the file it pointed to."
+++

```bash
t=/tmp/build.$$;  gen > "$t"             # a link there first, and gen writes through it

work=$(mktemp -d) || exit                # mode 700, a name nobody knew
trap 'rm -rf -- "${work:?}"' EXIT
gen > "$work/out" && mv -- "$work/out" "$dest/"
```

* **One `mktemp -d` for each run**, and every other name inside it. That also ends the clash between two runs.
* **`$$` is not a secret.** Process numbers are small and visible.
* **Do not count on the kernel.** With `fs.protected_symlinks=1` Linux refuses a stranger's link in `/tmp`. In a
  shared folder without the sticky bit root wrote through it.
* **Check that it worked.** With `t=$(mktemp)` and no check, a full disk leaves `t` empty.
* **Testing for a link and then writing is two steps.** Write the new file elsewhere and rename it. A rename
  replaces a link and does not follow it.
* **As root, do not write into a folder that a service owns.** Its account can swap the file. Do that step as
  the service's user.
* **For an atomic rename, make it in the target's folder**: `mktemp "$dest/.new.XXXXXX"`.
* **`mktemp` gives mode 600.** Set the mode you want before the move.
* **Always write the template with six X** and no suffix. BSD, GNU and busybox agree on little more.

Failure-mode check: **who else can create this name before the script does?**

Removing it again is `[R:cleanup-lives-in-an-exit-trap]`.
