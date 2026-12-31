// Traits and Generics in Rust
fn main() {
    let p = Point { x: 1, y: 2 };
    println!("p: {}", p.display());

    let nums = vec![1, 2, 3];
    println!("sum = {}", sum(&nums));
}

// Trait definition
trait Display {
    fn display(&self) -> String;
}

// Implement trait for a struct
struct Point {
    x: i32,
    y: i32,
}

impl Display for Point {
    fn display(&self) -> String {
        format!("({}, {})", self.x, self.y)
    }
}

// Generic function with trait bound
fn sum<T: std::ops::Add<Output = T> + Copy>(slice: &[T]) -> T {
    let mut total = slice[0];
    for &item in &slice[1..] {
        total = total + item;
    }
    total
}
