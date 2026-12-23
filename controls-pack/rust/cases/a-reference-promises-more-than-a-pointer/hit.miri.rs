//! fails: Undefined Behavior
#[repr(C)] struct Header { len: u32 }
#[repr(C)] struct Message { header: Header, data: [u8; 4] }
#[test]
fn reads_the_data_behind_the_header() {
    let message = Message { header: Header { len: 4 }, data: [1, 2, 3, 4] };
    let header = &message.header;
    let data = unsafe { (&raw const *header).add(1).cast::<u8>() };
    assert_eq!((unsafe { *data }, header.len, message.data[0]), (1, 4, 1));
}
