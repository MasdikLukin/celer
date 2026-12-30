fn main() {
    let mut x = 0.25_f64;
    for _ in 0..40_000_000_i64 {
        x = 3.75 * x * (1.0 - x);
    }
    println!("{x}");
}
