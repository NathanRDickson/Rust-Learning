# Rust-Learning

A small Rust project containing several self-contained examples that each
illustrate a different area of the language.  Each example can be run
independently with `cargo run --example <name>`.

## Requirements

* [Rust & Cargo](https://rustup.rs/) (edition 2021, any recent stable version)

## Running the examples

```bash
# Clone the repo and move into it
git clone https://github.com/NathanRDickson/Rust-Learning.git
cd Rust-Learning

# Run a specific example
cargo run --example variables
cargo run --example control_flow
cargo run --example structs_enums
cargo run --example ownership
cargo run --example error_handling
cargo run --example collections

# Run the main binary (prints a help message)
cargo run
```

## Examples

| Example | Topics covered |
|---|---|
| `variables` | Variables, mutability, shadowing, constants, scalar & compound types, type casting |
| `control_flow` | `if`/`else`, `loop` with return value, `while`, `for`, `match`, guards, `while let` |
| `structs_enums` | Structs, tuple structs, `impl` blocks, enums with data variants, `Display`, `if let` |
| `ownership` | Ownership, move semantics, `Clone`, borrowing, mutable references, slices |
| `error_handling` | `Option`, `Result`, the `?` operator, `From` trait, custom error types, combinators |
| `collections` | `Vec`, `HashMap`, iterators (`map`, `filter`, `fold`, `zip`, …), closures |
