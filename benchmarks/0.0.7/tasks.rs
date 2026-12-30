#[cfg(points)]
struct Point {
    x: i64,
    y: i64,
}
#[cfg(points)]
impl Point {
    fn norm2(&self) -> i64 {
        self.x * self.x + self.y * self.y
    }
}

#[cfg(points)]
fn main() {
    let points: Vec<_> = (0..2_000_000)
        .map(|i| Point {
            x: i % 1009,
            y: i % 257,
        })
        .collect();
    let total: i64 = points.iter().map(Point::norm2).sum();
    println!("{total}");
}
#[cfg(events)]
enum Event {
    Move(i64, i64),
    Add(i64),
    Skip,
}
#[cfg(events)]
fn event(i: i64) -> Event {
    if i % 5 == 0 {
        Event::Skip
    } else if i % 2 == 0 {
        Event::Move(i, i % 37)
    } else {
        Event::Add(i)
    }
}
#[cfg(events)]
fn main() {
    let events: Vec<_> = (0..1_000_000).map(event).collect();
    let mut total = 0i64;
    for e in events {
        match e {
            Event::Move(x, y) => total += x + y,
            Event::Add(n) => total += n,
            Event::Skip => {}
        }
    }
    println!("{total}");
}
