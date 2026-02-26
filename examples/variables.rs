// Example: Variables, Mutability, Shadowing, Constants, and Data Types

// Constants are always immutable and must have a type annotation.
const MAX_SCORE: u32 = 100;

fn main() {
    println!("=== Variables & Data Types ===\n");

    // --- Immutable vs mutable ---
    let x = 5;
    println!("Immutable x = {x}");

    let mut y = 10;
    println!("Mutable y before = {y}");
    y += 3;
    println!("Mutable y after  = {y}");

    // --- Shadowing ---
    // A new `let` binding can reuse the same name (even with a different type).
    let spaces = "   ";                  // &str
    let spaces = spaces.len();          // usize – shadowed with a different type
    println!("\nShadowing: spaces = {spaces}");

    let shadow = 5;
    let shadow = shadow * 2 + 1;        // 11
    println!("Shadowed value   = {shadow}");

    // --- Constants ---
    println!("\nConstant MAX_SCORE = {MAX_SCORE}");

    // --- Scalar types ---
    let integer: i32   = -42;
    let unsigned: u64  = 1_000_000;     // underscores improve readability
    let float: f64     = 98.6;      // body temperature in Fahrenheit
    let boolean: bool  = true;
    let character: char = '🦀';

    println!("\n--- Scalar types ---");
    println!("i32  : {integer}");
    println!("u64  : {unsigned}");
    println!("f64  : {float}");
    println!("bool : {boolean}");
    println!("char : {character}");

    // --- Compound types ---
    let tup: (i32, f64, &str) = (500, 6.4, "hello");
    let (a, b, c) = tup;              // destructuring
    println!("\n--- Tuple ---");
    println!("Destructured: a={a}, b={b}, c={c}");
    println!("Index access: tup.0 = {}", tup.0);

    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("\n--- Array ---");
    println!("arr    = {arr:?}");
    println!("arr[2] = {}", arr[2]);
    println!("length = {}", arr.len());

    // --- Type casting ---
    let big: i64 = 1_000;
    let small = big as i32;
    println!("\nType cast i64 → i32: {big} → {small}");
}
