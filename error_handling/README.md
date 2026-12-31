# Error Handling in Rust

Rust does not have exceptions. Instead, it uses the `Result` and `Option` types for error handling. This makes error cases explicit and checked at compile time.

## Key Concepts
- `Result<T, E>` for recoverable errors
- `Option<T>` for values that may be absent
- `unwrap`, `expect`, `?` operator for error propagation
- Custom error types

See `main.rs` for code and explanations.