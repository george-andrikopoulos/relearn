+++
tag = "R:uname-names-the-kernel"
title = "Choose a download by what the system's programs are, not by `uname -m`"
error_class = "Taking the architecture of a download from `uname -m` alone, which names the kernel or the emulation it was asked in, so the wrong binary is installed"
home = { kind = "domain", name = "shell" }
created = "2026-12-23"
origin = "codified"
source = "Commits nvm 779a34e; rustup bd08d35a; Homebrew install 3811bc4; containerd 89de113de, for the same mistake with `/proc/cpuinfo` -- read 2026-12-23"
status = { kind = "partial", by = "lint:sg:architecture-from-uname-alone", uncovered = "a script that looks at more than `uname` and still decides wrongly", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects. Three projects had fixed it: nvm, rustup and Homebrew's installer. The example ran on x86-64 Linux; the ARM and macOS cases are from the commits."
+++

`uname -m` answers for the kernel. The programs on the disk can be of another kind.

```bash
setarch i686 uname -m                    # i686, on a 64-bit system
od -An -tx1 -j4 -N1 /bin/sh              # 02: a 64-bit program. 01 is 32-bit
```

* **On Linux, read a program that is certainly there.** The fifth byte of an ELF file says 32 or 64 bits,
  and nvm reads it that way. A Raspberry Pi can have a 64-bit kernel with 32-bit programs.
* **On macOS, ask `sysctl hw.optional.arm64`.** A shell under Rosetta makes `uname -m` say `x86_64` on an
  ARM machine.
* **Find the C library as well.** Alpine has musl, and a program built for glibc fails there with "not
  found".
* **Run the program once after the download**, with `--version`, before it replaces the old one.
* **Let the user name the target**, with an option or a variable, and stop with a message for one you do not
  know.

Failure-mode check: **what would this script install in a 32-bit container on a 64-bit machine?**

Tools with one name and several authors are `[R:a-tool-has-many-authors]`.
