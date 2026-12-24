---
name: domain-unsafe-rust
description: "Engineering discipline for working in unsafe-rust. Covers: a buffer belongs to the kernel until it completes; a byte buffer has the alignment of a byte; a c string outlives its pointer; a callers code can panic half way; a foreign type states its layout; a handle closes itself; a last error is read at once; a panic stops at a foreign caller; a reference promises more than a pointer; a returned length is checked against the buffer; an unsafe block states its proof; memory is written before it is read; send and sync are claims; unsafe code runs under miri; unsafe stays behind a safe type"
---

# domain: unsafe-rust rules

## Keep an I/O buffer alive until its completion arrives, not until you lose interest [R:a-buffer-belongs-to-the-kernel-until-it-completes]

> Partly held by type:held_ffi::inflight::InFlight + lint:clippy::disallowed_methods[R:a-buffer-belongs-to-the-kernel-until-it-completes] where the controls pack is installed; a registered buffer, an address or iovec that an operation points to, and a ring of another crate is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits glommio 6466125; compio b5d3119; tokio-uring 4b0e07e; folly 47ba70b79, diffs read -- read 2026-12-23.

With `read`, the kernel has finished with the buffer when the call returns. With io_uring it finishes when the
completion arrives. Dropping a future or passing a timeout tells the kernel nothing.

```text
a read of a pipe is submitted, and then somebody writes to the pipe:
buffer freed, the same address given to a new owner     the new owner reads "written by the kernel"
ring closed, its memory still mapped                    buffer changed in 2000 of 2000 runs
ring closed and unmapped                                buffer changed in    0 of 2000 runs
cancelled, and both completions seen                    buffer unchanged
```

* **Give the buffer to the operation, and take it back from the completion.** So `read(buf).await` returns the
  buffer: `(result, buf)`. A safe function that takes a `&mut [u8]` cannot promise this.
* **`SEND_ZC` completes twice, and the buffer is yours after the second.** The first completion has `F_MORE`,
  the second `F_NOTIF`. A buffer filled again after the first changed 174080 of the 178176 bytes that arrived.
* **When a future is dropped, move its buffer to the driver.** The driver frees it when the completion comes.
* **A cancel is a request.** It has its own completion. Wait for that of the read as well: `-ECANCELED`, or a
  normal result.
* **At shutdown, cancel all and wait for all**, before you free anything.
* **Closing the ring is not enough.** A mapping keeps it alive, as the table shows. Reads from a disk were not
  tested.
* **The same holds for the address, the `iovec` and the `msghdr`** that the operation points to.
* **Miri does not see the kernel's writes.** Test by dropping the future and then letting the data arrive.

Failure-mode check: **if this future is dropped now, who owns the buffer until the kernel is done?**

What a dropped future leaves undone in general is `[R:a-dropped-future-stops-at-its-await]`.

## Read a structure out of bytes with read_unaligned or a checked cast [R:a-byte-buffer-has-the-alignment-of-a-byte]

> Partly held by lint:clippy::cast_ptr_alignment + type:zerocopy::FromBytes + pack-test:Miri[-Zmiri-symbolic-alignment-check] where the controls pack is installed; a cast through c_void or a type parameter that no Miri test runs is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits nix f4fc06d, 0a99945; rustix af0af27; arrow-rs 3a2c3568; winit 2b1c8cea; aya 5f0ff169; qdrant 95ce71103, diffs read; nix 15ed5a5 and memchr 4ee2398, messages read -- read 2026-12-23.

A `[u8]` promises alignment 1. The address is often a multiple of 8 by luck, since the allocator gave it, and
then all tests pass. winit crashed only on a Raspberry Pi.

```rust
#[repr(C)] #[derive(Clone, Copy)] struct Rec { len: u32, id: u32 }

let r = unsafe { &*b.as_ptr().cast::<Rec>() };                    // wrong
let r = unsafe { b.as_ptr().cast::<Rec>().read() };               // wrong too

assert!(b.len() >= size_of::<Rec>());
let r = unsafe { b.as_ptr().cast::<Rec>().read_unaligned() };     // right
```

```text
b begins at an odd address:   debug build                               release build    Miri
&*                            panics: misaligned pointer dereference    passes           Undefined Behavior
read()                        passes                                    passes           Undefined Behavior
read_unaligned()              passes                                    passes           passes
```

* **Copy the value out with `read_unaligned`**, after a test of the length.
* **Only for a type that every pattern of bytes fits.** A `bool`, an `enum` or a `char` in it is Undefined
  Behavior when the byte is wrong: Miri refused a `bool` read from a 2. Use `TryFromBytes` of `zerocopy`.
* **Let `zerocopy` or `bytemuck` do it** without `unsafe`. `Rec::read_from_bytes(b)` copies, and wants exactly
  the size of `Rec`. For a longer buffer take `read_from_prefix`.
  `Rec::ref_from_bytes(b)` borrows, and here it returned an error.
* **When the callee needs an aligned buffer, make one**: a `Vec<u64>`, or a wrapper with `#[repr(align(8))]`.
* **Turn on `clippy::cast_ptr_alignment`.** It is off by default, and it marked both wrong lines above.
* **Do not trust the debug check alone.** It saw the reference and not the `read()`. Run Miri.
* **Test at an odd address.** Put the bytes at offset 1 of an aligned array, so that luck cannot help.
* **For numbers use `u32::from_le_bytes`.** It needs no alignment, and it states the byte order.

Failure-mode check: **what in the type of this buffer says that its address is a multiple of 4?**

The other promises of a reference are `[R:a-reference-promises-more-than-a-pointer]`.

## Keep the owner of a string or buffer in a variable for as long as foreign code uses its pointer [R:a-c-string-outlives-its-pointer]

> Partly held by lint:clippy::disallowed_methods[R:a-c-string-outlives-its-pointer] + type:held_ffi::call::with_c_str + compiler:rustc::dangling_pointers_from_temporaries where the controls pack is installed; a C function that keeps the pointer after the call is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits git2-rs 262be4b, c01c276; rust-openssl ca248739, cc268677 -- read 2026-12-23, for what was added that day; the lint run with rustc 1.100.1.

```rust
let name = CString::new(name).map_err(|_| OpenError::NulInName)?;   // lives until the end of the scope
// SAFETY: `name` ends in a NUL and outlives the call, which does not keep the pointer.
let handle = unsafe { open_device(name.as_ptr()) };
```

* **The pointer lives to the end of the statement.** Used as an argument in that same statement it is valid.
  Stored with `let p = CString::new(t)?.as_ptr();` it dangles, and rustc says so
  (`dangling_pointers_from_temporaries`).
* **"No text" may come back as null.** `CStr::from_ptr(null())` is undefined behaviour, so the wrapper returns
  `Option`. git2-rs and rust-openssl each had to add the test.
* **A pointer keeps nothing alive.** The same holds for `Vec::as_ptr` and `Box`. A vector that grows also
  moves, which leaves earlier pointers dangling.
* **A `&str` has no NUL at its end.** Use `CString`, or a literal: `c"text"`.
* **A NUL inside the text cuts it short on the other side.** `CString::new` refuses it. For Windows
  strings check it yourself: a path checked as `ok.txt\0.exe` is not the path that is opened.
* **Windows takes UTF-16 with a NUL.** Use `OsStr::encode_wide().chain([0])`, not `str::encode_utf16`,
  for paths, since a path may hold what a `str` cannot. Call the `W` functions and not the `A` ones.
* **Text that arrives may be invalid.** Use `CStr::from_ptr(p).to_str()` and handle the error.
* **Read whether the function keeps the pointer.** If it does, the owner has to live as long, in a field
  beside the handle.
* **Who allocates also frees.** Return C's memory to C's `free`, and `CString::into_raw` to
  `CString::from_raw`.

Failure-mode check, for each `.as_ptr()`: **which variable owns this memory, and on which line does it
end?**

## Leave a value valid before each call into code you did not write, because that code can panic [R:a-callers-code-can-panic-half-way]

> Partly held by pack-test:held_ffi::testing::panic_everywhere where the controls pack is installed; a panic in a caller's drop, eq, hash or closure, and any container that no such test covers is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits hashbrown 1fa1dcc; rust-smallvec 04093b5, 1f40252, 26b2490; tokio a82bdeeb, 82e70af0; rayon 9bb8a6d; imbl-sized-chunks c438e1d1 -- read 2026-12-23. The two functions below were run under Miri, nightly 1.103.0 of 2026-12-18.

`T: Clone` lets the caller put any code in the middle of yours. If it panics, your destructor runs at
once, and it believes whatever `len` says at that moment.

```rust
unsafe { v.set_len(src.len()) };                    // a promise not yet kept
for (i, e) in src.iter().enumerate() {
    unsafe { p.add(i).write(e.clone()) };           // panics at the second element
}

for (i, e) in src.iter().enumerate() {
    let e = e.clone();                              // the caller's code runs first
    unsafe { v.as_mut_ptr().add(i).write(e) };
    unsafe { v.set_len(i + 1) };                    // true at every moment
}
```

```text
first form:   error: Undefined Behavior: reading memory at alloc40668[0x8..0x10], but memory is uninitialized
second form:  test clone_panics_guarded ... ok
```

* **List the calls that run the caller's code**: `clone`, `drop`, `eq`, `hash`, `cmp`, `next`, a closure, a
  `Waker`. `reserve` can panic as well, and smallvec had to repair that case.
* **Finish the change on your side first, or do not start it.** Make the call, then change the state.
* **Raise the length after each write, and lower it before you move elements out.** A leak after a panic
  is safe. A second drop is not.
* **Where the state must be wrong for a while, put the repair in a guard with a `Drop`.** The destructor
  runs on both ways out. tokio and rayon use one.
* **Test with a type that panics on the n-th call, for every n, under Miri.** The guard in hashbrown was
  wrong for the first element only.

Failure-mode check, for each call to a generic method or a closure: **if this line panics, what does the
destructor find?**

Lock state after a panic outside unsafe code is a question for the lock. Running Miri is
`[R:unsafe-code-runs-under-miri]`.

## A type shared with foreign code states its layout, and accepts every value the other side can send [R:a-foreign-type-states-its-layout]

> Partly held by compiler:rustc::improper_ctypes + compiler:const-assertion[size_of,offset_of] + pack-detector:ast-grep[bool-from-c] where the controls pack is installed; a Rust enum that receives a number it does not list is held by this instruction alone, and without the pack so is the whole rule.

```rust
#[repr(C)]
pub struct RawReply { kind: u32, length: u32 }          // plain numbers: any bits are valid

impl Reply { fn from_raw(raw: RawReply) -> Result<Self, UnknownKind> { Kind::known(raw.kind).map(Self) } }
```

* **`#[repr(C)]` on every struct that crosses**, and `#[repr(transparent)]` on a newtype around one
  field.
* **Receive numbers and make enums afterwards.** A Rust `enum` or `bool` with a value it does not list is
  undefined behaviour before any `match` runs. This is `[R:parse-dont-validate]` at the last edge there
  is.
* **Check the size at compile time**: `const _: () = assert!(size_of::<RawReply>() == 8);`, against the
  number from the C side.
* **Use `c_int`, `c_long` and `c_char`** where the header does. `c_long` has 32 bits on 64-bit Windows and
  64 on Linux, and `c_char` is signed on some machines and not on others.
* **Generate the declarations** with `bindgen`, or take them from `windows-sys` or `libc`. A wrong
  hand-written signature links without complaint.
* **Fill in the size field.** Many Windows structures begin with `cbSize`, and the call fails without it.
* **`Option<extern "C" fn()>` is the nullable function pointer.** A plain one may never be null.

Failure-mode check, for each field that arrives from outside: **which bit pattern would be invalid here,
and who rules it out?**

## A handle from the operating system is owned by a type that closes it once, and knows which value means failure [R:a-handle-closes-itself]

> Partly held by lint:clippy::disallowed_methods[R:a-handle-closes-itself] + type:OwnedFd + type:OwnedHandle + pack-detector:ast-grep[raw-handle-is-kept] where the controls pack is installed; a raw number in a local variable, and the failure value to test for before a handle is wrapped is held by this instruction alone, and without the pack so is the whole rule.

```rust
// SAFETY: `path` ends in a NUL and outlives the call. The other pointers may be null.
let raw = unsafe { CreateFileW(path.as_ptr(), GENERIC_READ, 0, null(), OPEN_EXISTING, 0, null_mut()) };
if raw == INVALID_HANDLE_VALUE { return Err(io::Error::last_os_error()); }
// SAFETY: `raw` was just returned to us, is valid, and nobody else owns it.
let file = unsafe { OwnedHandle::from_raw_handle(raw) };
```

* **Wrap it on the next line**, in `OwnedHandle` on Windows or `OwnedFd` on Unix. Every `?` after that
  closes it.
* **Read what failure looks like, for each function.** `CreateFileW` returns -1, `OpenProcess` and
  `CreateEventW` return null. The wrong test passes a failure on as a handle.
* **-1 is also a valid pseudo-handle**: the current process. A failed open passed on without a check can
  therefore act on your own process.
* **Match the closing call**: `CloseHandle`, `FindClose`, `RegCloseKey`, `CloseServiceHandle` and
  `closesocket` are different. Make a type for each, with a `Drop` that calls its own.
* **Never close what you only borrowed.** `BorrowedHandle<'_>` in a signature says so. A handle closed
  twice may by then belong to someone else.
* **Neither `Copy` nor `Clone`** for an owner. Duplicate with `try_clone`.
* **Do not let children inherit it**, unless that is the purpose.

Failure-mode check, for each raw handle: **what closes this if the next line returns early, and what
does its failure value look like?**

## Read the operating system's last error on the line after the call that failed [R:a-last-error-is-read-at-once]

> Partly held by pack-detector:ast-grep[last-error-by-hand] + type:held_ffi::os_call where the controls pack is installed; which return value means failure for the function called is held by this instruction alone, and without the pack so is the whole rule.

```rust
// SAFETY: `handle` is open and owned by us.
if unsafe { FlushFileBuffers(handle) } == 0 {
    return Err(io::Error::last_os_error());   // nothing between the call and this
}
```

The last error is one number for each thread, and any call may write to it, successful or not.
Formatting a message, dropping a `File` and allocating memory are calls.

* **Take it first, and do everything else afterwards.** `let error = io::Error::last_os_error();` comes
  before the log line that uses it.
* **Read it only after a failure.** After a success it is an old value or nothing.
* **Know how this function reports.** Some return the code itself (the registry functions and most
  `pthread_*` calls), COM returns an `HRESULT`, and Winsock has `WSAGetLastError`. For those the last
  error says nothing.
* **Where 0 is also a proper result**, as in `SetWindowLongPtrW`, set the last error to 0 before the
  call, and read it when 0 comes back.
* **On Unix, `EINTR` means "try again"** for most calls that wait. The standard library does that for
  its own calls and not for yours.
* **Name the call in the error**, with the number (`[R:errors-name-what-failed]`): "access denied" alone
  does not say to what.

Failure-mode check, for each `last_os_error`: **what runs between the failing call and this line,
destructors included?**

## A callback given to foreign code catches its own panics, because one that escapes ends the process [R:a-panic-stops-at-a-foreign-caller]

> Partly held by type:held_ffi::call::guard + pack-detector:ast-grep[extern-fn-without-a-catch] where the controls pack is installed; code in a callback before its guard, and a callback made by a macro is held by this instruction alone, and without the pack so is the whole rule.

```rust
extern "system" fn on_event(context: *mut c_void, code: u32) -> u32 {
    let outcome = std::panic::catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: `context` is the `&Handler` registered below, which outlives the registration.
        let handler = unsafe { &*context.cast::<Handler>() };
        handler.event(code)
    }));
    outcome.unwrap_or(ERROR_UNHANDLED_EXCEPTION)
}
```

A panic cannot travel through frames that Rust did not build. Since Rust 1.81 it aborts at the edge of
an `extern "C"` function. Before that, it was undefined behaviour.

* **Catch it in the outermost function**, and return the error value that the other side understands.
* **Put no logic there.** Convert the arguments, call a safe function that returns `Result`, and convert
  the answer. Then there is little that can panic.
* **Record the panic**, since the caller learns only a number.
* **`extern "C-unwind"`** exists for the case where both sides agree to let it pass.
* **With `panic = "abort"` nothing is caught.** The process ends at the first panic, so the rule is then
  not to panic at all.
* **The context pointer must outlive the last callback.** Unregister, wait until none is running, and
  only then free it.
* **A callback may arrive on another thread**, so what it reaches must be `Sync`.

For Python the same edge is `[R:a-panic-never-crosses-into-python]`.

Failure-mode check, for each `extern` function: **which line in it can panic, and what does the caller
receive then?**

## Make a reference only when all its promises hold; until then stay with raw pointers [R:a-reference-promises-more-than-a-pointer]

> Partly held by compiler:rustc::invalid_reference_casting + lint:clippy::mut_from_ref + pack-test:Miri where the controls pack is installed; an invented lifetime, and aliasing that no Miri test reaches is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits git2-rs 24344d7, 09269c6; libbpf-rs ac0ead9, c570d58; nix c98b13e -- read 2026-12-23, for what was added that day; the trybuild case run with rustc 1.100.1; gtk-rs-core 5002ac63, b5a4071e, read the same day, and the write through a shared reference run with Miri.

A `&T` promises that the address is aligned and not null, that a valid `T` is there, and that nobody
changes it while the reference lives. A `&mut T` promises that nobody else even looks. The optimiser
relies on all of this, whether or not you read anything.

* **Use `&raw const` and `&raw mut`** for the address of a field, so that no reference exists on the
  way: `&raw mut (*header).length`.
* **A pointer made from a reference reaches only what the reference covers.** From `&header` you may
  not step to the data behind the header, though the address is right. Keep the pointer to the whole
  buffer and derive both from it. The program prints the right value either way, and Miri reports the
  undefined behaviour. quinn fixed three of these in its control-message code (9e1c1e57,
  b4653802, b83e917b).
* **Give C a pointer from `&raw mut` when C writes through it.** `&out as *const u32 as *mut u32` compiles,
  and the optimiser may still treat `out` as constant. Debug and release builds printed the right number, and
  Miri reported a write through a shared reference. gtk-rs had this twice (5002ac63, b5a4071e).
  `clippy::ptr_cast_constness` marks the cast.
* **Read a packed or received structure with `read_unaligned`**, by value
  (`[R:a-byte-buffer-has-the-alignment-of-a-byte]`). A reference to a packed
  field does not compile (E0793).
* **Never have two `&mut` to one place**, not even briefly or on one thread. Get several from a slice
  with `split_at_mut`.
* **Memory that others change is never behind a plain reference**: shared memory, a buffer the kernel
  is still filling, a device register. Use atomics or raw pointers.
* **A reference to a `static mut` is refused by edition 2024.** Use an atomic, a `Mutex` or a
  `OnceLock`.
* **A slice needs a valid pointer even when it is empty.** `slice::from_raw_parts(null(), 0)` is
  undefined behaviour, and C often passes exactly that, so test for null first.
* **A lifetime made from a raw pointer is invented.** Tie it to something real in the signature, or the
  compiler accepts any. `fn name<'a>(&self) -> &'a CStr` hands out a `'static` string from a value about to be
  dropped. Three binding crates had shipped this; the repair is `&self -> &CStr`.
* **Tie it to the value that can free the memory, not to a longer one.** In libbpf-rs the name was tied to the
  object. Another method on the map could free it first (c570d58).
* **Hold that with a test that must not compile.** Write the wrong use in a file for `trybuild`, and expect
  `E0597`. No lint reports an invented lifetime.

Failure-mode check, for each `&*pointer`: **who else can write here while this reference lives?**

## Check a length returned by foreign code against the buffer, in the right unit, before using it [R:a-returned-length-is-checked-against-the-buffer]

> Partly held by lint:clippy::disallowed_methods[R:a-returned-length-is-checked-against-the-buffer] + lint:clippy::indexing_slicing + type:held_ffi::call::ask + pack-detector:ast-grep[slice-from-a-foreign-pointer] where the controls pack is installed; a length counted in characters and used as bytes, and a length larger than the memory is held by this instruction alone, and without the pack so is the whole rule.

> Written down from Commits rust-openssl 1d109020, 5af6895c; rustix c9ad9d3 -- read 2026-12-23, for what was added that day.

```rust
loop {
    let capacity = u32::try_from(buffer.len())?;
    // SAFETY: the pointer and the capacity describe `buffer`, counted in UTF-16 units.
    let returned = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), capacity) };
    if returned == 0 { return Err(io::Error::last_os_error().into()); }
    if returned < capacity { return Ok(OsString::from_wide(&buffer[..returned as usize])); }
    buffer.resize(returned as usize, 0);
}
```

* **Three answers in one number**: failure, written, or needed. Read the documentation for each function
  and handle all three.
* **Ask, allocate, and ask again, in a loop.** What is measured can grow between the two calls.
* **Characters or bytes?** Most `W` functions count UTF-16 units. The registry functions and many
  structures count bytes. Off by a factor of two is an overflow.
* **With the NUL or without?** Often with it when it says what it needs, and without it when it says what
  it wrote.
* **Slice with bounds checks**, `&buffer[..n]`, and never with `get_unchecked` or `from_raw_parts` on a
  number from outside. A wrong length is then a panic and not a leak of memory.
* **A length that a callback returns is also from outside**, even if the callback is safe Rust. rust-openssl
  passed it on to C, which read past the buffer and sent the bytes to the peer. Compare it with the length of
  the slice you handed out.
* **Convert lengths with `try_from`**, and compute sizes with `checked_mul`.
* **Give the pair to one function**: a slice in the signature makes a pointer with the wrong length
  impossible to pass.

Failure-mode check, for each returned length: **if this number were the largest possible, what would the
next line do?**

## Every unsafe block says why it is sound, and holds one operation [R:an-unsafe-block-states-its-proof]

> Partly held by lint:clippy::undocumented_unsafe_blocks + lint:clippy::multiple_unsafe_ops_per_block + pack-detector:ast-grep[safety-without-a-reason] where the controls pack is installed; whether the stated reason is true is held by this instruction alone, and without the pack so is the whole rule.

`unsafe` does not switch checks off. It moves them from the compiler to you. The comment is the check.

```rust
// SAFETY: `index < self.len` was tested above, and the first `len` slots are
// initialised, which is this type's invariant.
let value = unsafe { self.slots.get_unchecked(index).assume_init_ref() };
```

* **Answer the callee's `# Safety` section point by point.** "The pointer is valid" repeats the
  question. Say which line made it valid, and what keeps it so.
* **One operation to a block**, so that each reason belongs to one act.
* **An `unsafe fn` lists what its caller must guarantee**, under `# Safety`. Its body still uses
  `unsafe` blocks. Edition 2024 warns where they are missing.
* **Mark a function `unsafe` if any argument can make it unsound**, even when every caller today is
  careful. A safe function must be sound for everything that compiles.
* **Turn the lints on**: `clippy::undocumented_unsafe_blocks`,
  `clippy::multiple_unsafe_ops_per_block`, and `unsafe_code = "forbid"` in each crate that needs none.
* **Speed is a reason only with a measurement** (`[R:verify-the-abstraction-compiled-away]`). Often the
  optimiser had already removed the bounds check.

Failure-mode check, for each block: **which later change elsewhere would make this comment false, and
would whoever makes it see it?**

## Reserved memory is not a value until it has been written, so hold it as MaybeUninit [R:memory-is-written-before-it-is-read]

> Partly held by lint:clippy::disallowed_methods[R:memory-is-written-before-it-is-read] + lint:clippy::uninit_vec + pack-test:Miri where the controls pack is installed; padding, and the one place where `set_len` is allowed is held by this instruction alone, and without the pack so is the whole rule.

```rust
let mut buffer: Vec<u8> = Vec::with_capacity(size);
// SAFETY: `read_into` writes at most `size` bytes to this address and returns how many.
let written = unsafe { read_into(buffer.as_mut_ptr(), size) };
assert!(written <= size);
// SAFETY: the first `written` bytes were initialised by the call above.
unsafe { buffer.set_len(written) };
```

* **`set_len` comes after the write**, with the number of bytes that were really written.
* **Start with `vec![0; n]`.** Zeroing is usually too cheap to notice, and nothing needs to be proved.
  Go on only with a measurement.
* **Use `MaybeUninit<T>`** for one value, or `[MaybeUninit<T>; N]` for an array, and `assume_init` once
  everything is written. `mem::uninitialized` is never right.
* **`mem::zeroed` is valid only where all zeros are a value.** References, `NonNull`, `Box` and function
  pointers have none. For a plain Windows structure it is the usual way.
* **Padding is uninitialised too.** Viewing a struct as bytes to write or to hash reads it. `zerocopy` and
  `bytemuck` refuse such types at compile time.
* **It can also leak.** Sending a buffer that was never filled sends old memory.
* **If a panic can happen half way**, the elements written so far are not dropped, or are dropped twice,
  unless a guard counts them.

Failure-mode check, for each `set_len` and `assume_init`: **which line wrote the last byte, and what if it
wrote fewer?**

## Implement Send or Sync by hand only with the reason written down, because the compiler had refused for one [R:send-and-sync-are-claims]

> Partly held by type:held_ffi::never_send + pack-detector:ast-grep[send-without-a-bound] + lint:clippy::non_send_fields_in_send_ty where the controls pack is installed; a raw pointer in a type that no such line covers, a type without parameters, and a bound that is too weak is held by this instruction alone, and without the pack so is the whole rule.

Raw pointers are neither `Send` nor `Sync`, so that whoever builds on one has to decide. The error is a
question: may another thread use this, and drop it?

```rust
// SAFETY: the pointer is the only one to its allocation, as in `Box<T>`, so moving
// the owner to another thread moves the data with it.
unsafe impl<T: Send> Send for Buffer<T> {}
```

* **`Send`: another thread may own it and drop it.** False for a window, a COM object in an apartment, and
  a lock guard that must be released where it was taken.
* **`Sync`: two threads may use `&T` at once.** False as soon as a `&self` method changes something without
  a lock or an atomic.
* **Carry the bound over**: `T: Send` for `Send`, and usually `T: Sync` for `Sync`. Without it, your type
  smuggles an `Rc` across.
* **Decide the two separately.** Many foreign handles may move and may not be shared.
* **State "never" as well.** A `PhantomData` of `*const ()` as a field makes a type stay on its thread, whatever
  its other fields are.
* **Pin the decision with a test**: `const fn send<T: Send>() {} const _: () = send::<Buffer<u8>>();`.
* **Ask the library's documentation** which threads may call it. "Thread-safe" and "may be used from any
  one thread" are different promises.

Failure-mode check, for each such `impl`: **two threads hold this at the same moment and both call every
method: what goes wrong?**

## Tests over unsafe code run under Miri, because a passing test proves nothing about undefined behaviour [R:unsafe-code-runs-under-miri]

> Partly held by pack-detector:gates/unsafe-needs-miri.sh where the controls pack is installed; an unsafe block that no Miri test reaches is held by this instruction alone, and without the pack so is the whole rule.

```bash
rustup +nightly component add miri
cargo +nightly miri test -p the-crate-with-unsafe
```

Miri interprets the program and checks each access: bounds, alignment, initialisation, aliasing, data
races and leaks. It sees only what a test executes.

* **Run it on every change to the crate with the unsafe code**, as its own step of the gate. It is far
  slower than a normal run, so keep that crate small (`[R:unsafe-stays-behind-a-safe-type]`).
* **Miri cannot call most foreign functions.** Put them behind a trait or a `cfg(miri)` stub, and test the
  code around them. For the calls themselves use AddressSanitizer
  (`-Zsanitizer=address`, on Linux and macOS).
* **Try several schedules** for code with threads: `MIRIFLAGS="-Zmiri-many-seeds"`. Use `loom` to try all
  of them for a small structure.
* **Test another target** with `--target`: a big-endian and a 32-bit one find assumptions about layout.
* **Write tests for the edges**: empty, one element, full, a panic in the middle, a drop half way.
* **No report is not a proof.** It says that these runs were clean.

Failure-mode check: **which unsafe block does no Miri test execute?**

## Put unsafe code in one small module behind a type that cannot be misused [R:unsafe-stays-behind-a-safe-type]

> Partly held by compiler:rustc::unsafe_code[forbid] + lint:clippy::not_unsafe_ptr_arg_deref + pack-detector:ast-grep[public-field] where the controls pack is installed; a safe method that breaks the invariant of the type is held by this instruction alone, and without the pack so is the whole rule.

An unsafe block relies on facts made true elsewhere: a length, a non-null pointer, a lock that is held.
Whoever can change those facts can cause undefined behaviour from safe code.

* **The module is the boundary.** Private fields limit who can break the invariant to this file
  (`[R:private-fields-only]`). A `len` that the crate can set, beside a raw pointer, has made every line of the
  crate part of the proof.
* **Wrap each foreign function once**, in a safe function that takes and returns Rust types: a slice
  and not a pointer with a length, `Result` and not a code, an owned handle and not an integer.
* **Write the invariant on the type**, and let each `SAFETY` comment cite it.
* **Let types carry the conditions.** `NonNull<T>` for "never null", `&mut self` for "nobody else is
  using it", a lifetime for "not longer than the buffer", a typestate for "only after open"
  (`[R:typestate-for-protocols]`). Each is one sentence fewer to prove.
* **Look for a crate first.** `zerocopy`, `bytemuck`, `rustix`, `socket2` and `windows` have done many of
  these wrappers, and others have read them.
* **Keep it small enough to read in one sitting.** If a change to logic requires a look at unsafe
  code, the boundary is in the wrong place.

Failure-mode check, for each type that uses `unsafe`: **can I cause undefined behaviour from outside
this module without writing `unsafe`?**

<!-- relearn:generated v0.9.0 sha256=46d84796fcdc88f9efed626d9e72011cc7853a16c2233ed89b3cfa7c7e68b991 rules=R:a-buffer-belongs-to-the-kernel-until-it-completes,R:a-byte-buffer-has-the-alignment-of-a-byte,R:a-c-string-outlives-its-pointer,R:a-callers-code-can-panic-half-way,R:a-foreign-type-states-its-layout,R:a-handle-closes-itself,R:a-last-error-is-read-at-once,R:a-panic-stops-at-a-foreign-caller,R:a-reference-promises-more-than-a-pointer,R:a-returned-length-is-checked-against-the-buffer,R:an-unsafe-block-states-its-proof,R:memory-is-written-before-it-is-read,R:send-and-sync-are-claims,R:unsafe-code-runs-under-miri,R:unsafe-stays-behind-a-safe-type -- DO NOT EDIT; regenerate with `relearn build` -->
