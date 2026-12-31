// Ownership and Borrowing in Rust
fn main() {
    // Ownership: each value has a single owner
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved to s2, s1 is now invalid
    // println!("{}", s1); // ERROR: value borrowed after move
    println!("s2 = {}", s2);

    // To clone (deep copy), use clone()
    let s3 = s2.clone();
    println!("s2 = {}, s3 = {}", s2, s3);

    // Borrowing: pass by reference
    let len = calculate_length(&s2); // &s2 is an immutable reference
    println!("Length of s2 = {}", len);

    // Mutable reference
    let mut s4 = String::from("hi");
    change(&mut s4);
    println!("s4 after change = {}", s4);

    // Slices: borrowed views into collections
    let arr = [1, 2, 3, 4, 5];
    let slice = &arr[1..4]; // slice of arr: elements 1,2,3
    println!("slice = {:?}", slice);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn change(s: &mut String) {
    s.push_str(", world");
}
