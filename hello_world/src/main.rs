fn main() {
    println!("Hello, world!");

    let a: i32 = 5;
    print!("{} ", a);
    // a = 569; -> not allowed, let creates a non mutable by default
    //
    let mut x: i32 = 95;
    print!("{} ", x);
    x = 10;
    println!("{} ", x);
}
