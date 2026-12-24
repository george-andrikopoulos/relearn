+++
tag = "R:a-field-from-the-wire-declares-its-byte-order"
title = "Declare the byte order of each field from the wire or the disk"
error_class = "Declaring a header field from the network or the disk as u32 or u16, so a missing byte-order conversion compiles without a warning, works between machines of one kind and is wrong on the other kind"
home = { kind = "domain", name = "kernel-module" }
created = "2026-12-23"
origin = "codified"
source = "Commits ovpn-dco 3e9e3ef, fd3dac4; drbd 47916511; linux-apfs-rw a7bfd1c; linux-exfat-oot 01a7b8c; drbd 1dff27a5, 08d8689c, 886336dc; zfs 9f3950433, diffs read -- read 2026-12-23"
status = { kind = "partial", by = "lint:sparse base types + pack-detector:wire-plain.sh", uncovered = "whether a wire structure that is not packed, or a netlink getter, has the right type", date = "2026-12-23" }
incident = "Codification-dated, not single-incident: written 2026-12-23 from bug-fix commits in other people's projects, and from a test run the same day. ovpn-dco, exFAT, linux-apfs-rw and ZFS had repaired byte-order mistakes, sparse having found those of linux-apfs-rw, and DRBD changed its headers to declared types. sparse was run on the example against the 7.0.14 tree."
+++

A plain `u32` does not say in which order its bytes are. x86 and most arm64 machines are little-endian, so two
of them agree with each other and are both wrong.

```c
struct hdr_plain { u32    len; };
struct hdr_wire  { __le32 len; };

u32 plain_len(const struct hdr_plain *h) { return h->len; }               /* silent */
u32 wire_len(const struct hdr_wire *h)   { return h->len; }               /* the same mistake */
u32 wire_ok(const struct hdr_wire *h)    { return le32_to_cpu(h->len); }
```

```text
sparse:  wire.c: warning: incorrect type in return expression (different base types)
         wire.c:    expected unsigned int
         wire.c:    got restricted __le32 const [usertype] len
gcc:     nothing about any of the three
```

The bytes `00 00 01 02` are 258 in network order, and 33619968 as a plain `u32` on x86.

* **Use `__be32` or `__le32` in every structure that is sent or stored.** Keep `u32` for memory.
* **Run sparse in CI**, with `make C=2`, and let a new endian warning fail the build. Without it the types say
  nothing.
* **Convert once, at the edge**, and give the converted value another name.
* **Read a netlink attribute with the getter of its own width.** ovpn-dco mixed `u8` and `u16`, and the number
  was wrong only on big-endian machines.
* **Use `get_unaligned_be32` for a field at any address.**
* **Test with bytes that you wrote out by hand**, and not with a header made by the same code. A run on a
  big-endian machine is better still. That was not done here.

Failure-mode check: **which tool would complain if this field were used without its conversion?**

The layout of such a structure in Rust is `[R:a-foreign-type-states-its-layout]`.
