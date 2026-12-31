# Ownership and Borrowing in Rust

Ownership is Rust’s core concept for memory safety without a garbage collector. Understanding this is key to writing safe and efficient Rust code.

## Key Concepts
- Each value has a single owner.
- Values are moved (not copied) by default.
- Borrowing: references (`&T` for immutable, `&mut T` for mutable).
- Slices: borrowed views into collections.
- The compiler enforces borrowing rules at compile time.

See `main.rs` for code and explanations.