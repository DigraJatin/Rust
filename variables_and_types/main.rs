// Variables and Types in Rust
fn main() {
    // Immutable variable (default)
    let x = 5;
    println!("x = {}", x);

    // Mutable variable
    let mut y = 10;
    println!("y = {}", y);
    y = 20;
    println!("y changed to {}", y);

    // Shadowing (reusing variable name)
    let x = x + 1;
    println!("shadowed x = {}", x);

    // Scalar types
    let a: i32 = -42; // 32-bit signed integer
    let b: u64 = 123; // 64-bit unsigned integer
    let f: f64 = 3.14; // 64-bit float
    let c: char = 'R'; // Unicode scalar value
    let flag: bool = true;
    println!("a = {}, b = {}, f = {}, c = {}, flag = {}", a, b, f, c, flag);

    // Tuple
    let tup: (i32, f64, char) = (500, 6.4, 'z');
    let (x, y, z) = tup; // destructuring
    println!("Tuple: x = {}, y = {}, z = {}", x, y, z);
    println!("Tuple access: tup.0 = {}", tup.0);

    // Array
    let arr = [1, 2, 3, 4, 5];
    println!("arr[0] = {}", arr[0]);
    // Arrays are fixed-size, stack-allocated
    // For dynamic arrays, use Vec (see collections)
}
