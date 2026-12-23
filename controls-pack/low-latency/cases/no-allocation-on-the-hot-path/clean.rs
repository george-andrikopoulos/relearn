use hot_path::alloc_count::{Counting, assert_no_alloc};
#[global_allocator]
static A: Counting = Counting;
fn main() {
    assert_no_alloc(|| {
        let mut v=[1u8;2]; v[1]=2; std::hint::black_box(v);
    });
}
