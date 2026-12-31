# Lifetimes in Rust

Lifetimes are Rust’s way of tracking how long references are valid. They prevent dangling references at compile time.

## Key Concepts
- Every reference has a lifetime
- Lifetime annotations (`'a`) tell the compiler how long references live
- Most lifetimes are inferred, but sometimes you must annotate
- Lifetime elision rules

See `main.rs` for code and explanations.