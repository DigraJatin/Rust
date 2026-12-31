// Control Flow in Rust
fn main() {
    // if expression
    let n = 7;
    if n < 10 {
        println!("n is less than 10");
    } else {
        println!("n is 10 or more");
    }

    // if as an expression
    let big = if n > 5 { true } else { false };
    println!("big = {}", big);

    // loop (infinite loop, break to exit)
    let mut count = 0;
    loop {
        count += 1;
        if count == 3 {
            println!("loop break at count = {}", count);
            break;
        }
    }

    // while loop
    let mut x = 0;
    while x < 3 {
        println!("while x = {}", x);
        x += 1;
    }

    // for loop (over a range)
    for i in 0..5 {
        println!("for i = {}", i);
    }

    // match (like switch, but more powerful)
    let num = 2;
    match num {
        1 => println!("one"),
        2 | 3 => println!("two or three"),
        4..=10 => println!("between four and ten"),
        _ => println!("something else"),
    }

    // if let (pattern matching for single pattern)
    let some_option = Some(42);
    if let Some(val) = some_option {
        println!("if let: val = {}", val);
    }
}
