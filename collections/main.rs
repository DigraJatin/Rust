// Collections in Rust
use std::collections::HashMap;

fn main() {
    // Vector (Vec<T>)
    let mut v = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    println!("v = {:?}", v);

    // Accessing elements
    let third = v[2];
    println!("third = {}", third);
    match v.get(10) {
        Some(val) => println!("v[10] = {}", val),
        None => println!("No element at index 10"),
    }

    // Iterating
    for x in &v {
        println!("vec element: {}", x);
    }

    // HashMap
    let mut scores = HashMap::new();
    scores.insert("Blue", 10);
    scores.insert("Red", 50);
    println!("scores = {:?}", scores);

    // Iterators and methods
    let doubled: Vec<_> = v.iter().map(|x| x * 2).collect();
    println!("doubled = {:?}", doubled);

    let evens: Vec<_> = v.iter().filter(|&&x| x % 2 == 0).collect();
    println!("evens = {:?}", evens);
}
