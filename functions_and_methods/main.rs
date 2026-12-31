// Functions and Methods in Rust
fn main() {
    // Basic function
    greet("Rustacean");

    // Function with return value
    let sum = add(2, 3);
    println!("2 + 3 = {}", sum);

    // Methods (functions attached to types)
    let p = Point { x: 3.0, y: 4.0 };
    println!("p length = {}", p.length());

    // Closures (anonymous functions)
    let square = |x: i32| x * x;
    println!("square(6) = {}", square(6));

    // Passing closures as arguments
    apply(square, 5);
}

fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b // no semicolon = return this value
}

struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

fn apply<F>(f: F, val: i32)
where
    F: Fn(i32) -> i32,
{
    println!("apply: {}", f(val));
}
