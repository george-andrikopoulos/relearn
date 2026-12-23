//! fails: Undefined Behavior
#[repr(C)] struct Record { kind: u8, size: u32 }
#[test]
fn a_record_as_bytes() {
    let r = Record { kind: 1, size: 2 };
    let bytes = unsafe { std::slice::from_raw_parts((&raw const r).cast::<u8>(), size_of::<Record>()) };
    assert!(bytes.iter().map(|b| u32::from(*b)).sum::<u32>() < 4000);
    assert_eq!((r.kind, r.size), (1, 2));
}
