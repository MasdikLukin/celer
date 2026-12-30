fn main() {
    let mut x = 17_u64;
    for i in 0..50_000_000_u64 {
        x = (x * 31 + i) % 1_000_000_007;
    }
    println!("{x}");
}
