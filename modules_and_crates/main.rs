// Modules and Crates in Rust
mod my_module; // declares module from my_module.rs

fn main() {
    my_module::hello();
    println!("PI = {}", my_module::PI);
}
