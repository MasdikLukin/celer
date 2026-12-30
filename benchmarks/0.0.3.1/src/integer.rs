fn main() {
    let mut x = 17_i64;
    for i in 0..50_000_000_i64 {
        x = (x * 31 + i) % 1_000_000_007;
    }
    println!("{x}");
}
