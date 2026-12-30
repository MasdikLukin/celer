fn main() {
    #[cfg(lookup)]
    let total = {
        let mut table = std::collections::HashMap::new();
        for i in 0..250000i64 {
            table.insert(i, i * 3);
        }
        let mut total = 0i64;
        for i in 0..1000000i64 {
            total += table[&((i * 7919) % 250000)];
        }
        total
    };
    #[cfg(squares)]
    let xs: Vec<i64> = (0..2000000i64).map(|i| i * i).collect();
    #[cfg(any(append, reserved))]
    let xs = {
        #[cfg(append)]
        let mut xs = Vec::new();
        #[cfg(reserved)]
        let mut xs = Vec::with_capacity(3000000);
        for i in 0..3000000i64 {
            xs.push(i % 1009);
        }
        xs
    };
    #[cfg(not(lookup))]
    let total: i64 = xs.iter().sum();
    println!("{total}");
}
