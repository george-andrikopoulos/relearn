+++
tag = "R:a-module-is-signed-for-the-kernel-that-enforces-it"
title = "Sign a module with a key the target kernel trusts, and test the load where signatures are enforced"
error_class = "Building and testing a module on a kernel that does not enforce module signatures, then shipping it to one that does, such as a Secure Boot machine in lockdown, where the unsigned module is refused at load"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-21"
origin = "codified"
source = "Linux Documentation/admin-guide/module-signing.rst and Documentation/admin-guide/tainted-kernels.rst at docs.kernel.org; kernel/module/signing.c at torvalds/linux tag v6.8; the .config of Ubuntu linux-headers-6.8.0-155-generic; /proc/config.gz of WSL 6.6.114.1 -- read, and modinfo run on a module built against the 6.8 headers, 2026-12-21; nothing was signed or loaded; stripping run 2026-12-23 on Ubuntu 7.0.0-56 in a virtual machine, with and without enforcement"
status = { kind = "partial", by = "pack-test:load-enforced.sh + pack-detector:module-gate.sh --signed", uncovered = "whether the image tested is the kernel it ships to, with the keys enrolled there", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-21 with the rest of the kernel-module set. The WSL 6.6.114.1 kernel has CONFIG_MODULE_SIG unset, so it never checks a signature. Ubuntu's 6.8.0-155-generic sets CONFIG_MODULE_SIG and CONFIG_SECURITY_LOCKDOWN_LSM and leaves CONFIG_MODULE_SIG_FORCE unset, so, as module_sig_check in v6.8 shows, an unsigned module is refused there only when the kernel is locked down, which depends on how the machine boots. A module built out of tree against those headers had no signature fields in modinfo."
+++

Whether an unsigned module loads is decided by the target machine, not by the build. A test on a
kernel that never checks signatures says nothing about one that does.

```text
WSL 6.6.114.1:        # CONFIG_MODULE_SIG is not set           never checks
Ubuntu 6.8.0-155:     CONFIG_MODULE_SIG=y                       checks
                      # CONFIG_MODULE_SIG_FORCE is not set      refuses only in lockdown
$ modinfo hello.ko    # built against the 6.8 headers: no signer, no sig_key fields
```

* **Find out whether the target enforces signatures** before the first build: its
  `CONFIG_MODULE_SIG_FORCE` or `module.sig_enforce`, whether it boots with Secure Boot, and its
  lockdown state in `/sys/kernel/security/lockdown`.
* **Sign with `scripts/sign-file`** from the target's tree: hash, private key, certificate, module.
  Ship the certificate to the target through MOK enrolment or the kernel's built-in keyring.
* **Let DKMS sign on rebuild**, with a key enrolled once per machine. A module rebuilt for a new
  kernel needs a new signature.
* **Sign after stripping, never before.** The signature is appended outside the ELF container. `strip` and
  a plain `objcopy in.ko out.ko` leave it out, exit 0 and say nothing. Ubuntu's signed `dummy.ko` loaded
  with `module.sig_enforce=1`. After `strip --strip-debug` the load gave "Key was rejected by service", and
  without enforcement it loaded and set the taint flag `E`.
* **Look at the file that you ship**: `modinfo -F signer x.ko` prints nothing when the signature has gone.
* **Keep the private key off the build machines that do not need it.** Anyone with the key can
  load code into every kernel that trusts it.
* **Test one load on a machine that enforces**, with the shipped artefact. A permissive kernel
  loads an unsigned module and only marks it with the taint flag `E`.

Failure-mode check: **on the machine this module ships to, what refuses it, and has this exact file been loaded there?**

Testing through the target's own load path is `[R:verify-through-production-path]`.
