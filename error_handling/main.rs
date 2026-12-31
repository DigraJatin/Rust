// Error Handling in Rust
use std::fs::File;
use std::io::{self, Read};

fn main() {
    // Option: value may be absent
    let maybe_val = Some(5);
    match maybe_val {
        Some(x) => println!("maybe_val = {}", x),
        None => println!("maybe_val is None"),
    }

    // Result: error handling
    match read_username_from_file() {
        Ok(username) => println!("Username: {}", username),
        Err(e) => println!("Error: {}", e),
    }

    // Using unwrap (panics on error)
    let f = File::open("Cargo.toml");
    let _f = f.unwrap_or_else(|err| {
        panic!("Failed to open file: {}", err);
    });
}

fn read_username_from_file() -> Result<String, io::Error> {
    let mut f = File::open("username.txt")?; // ? propagates error
    let mut s = String::new();
    f.read_to_string(&mut s)?;
    Ok(s)
}
