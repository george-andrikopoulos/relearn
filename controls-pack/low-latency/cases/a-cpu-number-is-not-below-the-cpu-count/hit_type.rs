use hot_path::cpu_slots::CpuId;
fn main() {
    let table = vec![0u64; std::thread::available_parallelism().expect("a count").get()];
    println!("{}", table[CpuId::now()]);
}
