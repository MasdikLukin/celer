fn main() {
    let mut count = 0_i64;
    for n in 2..=1_000_000_i64 {
        let mut d = 2_i64;
        while d * d <= n {
            if n % d == 0 { break; }
            d += 1;
        }
        if d * d > n { count += 1; }
    }
    println!("{count}");
}
