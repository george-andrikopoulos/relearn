use hot_path::{machine::Ready, measure::{Budget, Cold, Warm, cold, warm}};
use std::{hint::black_box, path::Path};
fn main() {
    let on = Ready::check(Path::new(&std::env::args().nth(1).expect("a root")), 3).expect("this machine can produce the number");
    let work = || (0..20_000u64).for_each(|i| { black_box(i); });
    let mut far = vec![0u8; 32 << 20];
    let burst = cold(&on, 5, || far.iter_mut().step_by(64).for_each(|b| *b = b.wrapping_add(1)), work);
    assert!(Budget::<Cold>::new(500, 1_000_000_000).met_by(&burst));
    assert!(Budget::<Warm>::new(500, 1_000_000_000).met_by(&warm(&on, 200, work).expect("steady")));
}
