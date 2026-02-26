// Example: Ownership, Borrowing, References, and Slices
//
// Rust's ownership system is its most distinctive feature.  It guarantees
// memory safety at compile time without a garbage collector.

fn takes_ownership(s: String) {
    println!("  took ownership of: \"{s}\"");
}   // s is dropped here

fn makes_copy(n: i32) {
    println!("  copy of integer: {n}");
}   // n is dropped, but the caller's copy is unaffected

fn gives_ownership() -> String {
    String::from("hello from gives_ownership")
}

// Borrowing: takes a reference, does NOT take ownership
fn length_of(s: &str) -> usize {
    s.len()
}

// Mutable reference: allows modification without taking ownership
fn append_world(s: &mut String) {
    s.push_str(", world");
}

// Slices: references to a contiguous sequence
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s   // whole string is one word
}

fn main() {
    println!("=== Ownership & Borrowing ===\n");

    // --- Move semantics ---
    println!("--- Move semantics ---");
    let s1 = String::from("hello");
    takes_ownership(s1);
    // s1 is no longer valid here — the value was moved into the function.

    let n = 42;         // i32 implements Copy
    makes_copy(n);
    println!("  n is still usable: {n}");

    // --- Clone to keep the original ---
    println!("\n--- Clone ---");
    let original = String::from("Rust");
    let cloned = original.clone();
    println!("  original = \"{original}\"  (still valid)");
    println!("  cloned   = \"{cloned}\"");

    // --- Return values transfer ownership ---
    println!("\n--- Returning ownership ---");
    let returned = gives_ownership();
    println!("  received: \"{returned}\"");

    // --- Borrowing (immutable references) ---
    println!("\n--- Immutable borrowing ---");
    let owned = String::from("ownership example");
    let len = length_of(&owned);   // pass a reference, not ownership
    println!("  \"{owned}\" has length {len}  (owned is still valid)");

    // Multiple immutable references are fine simultaneously
    let r1 = &owned;
    let r2 = &owned;
    println!("  r1 = \"{r1}\", r2 = \"{r2}\"");

    // --- Mutable references ---
    println!("\n--- Mutable borrowing ---");
    let mut mutable = String::from("hello");
    append_world(&mut mutable);
    println!("  after append_world: \"{mutable}\"");
    // Only ONE mutable reference to a value at a time is allowed.

    // --- Slices ---
    println!("\n--- Slices ---");
    let sentence = String::from("hello world today");
    let word = first_word(&sentence);
    println!("  first word of \"{sentence}\" is \"{word}\"");

    let numbers = [10, 20, 30, 40, 50];
    let slice = &numbers[1..4];     // borrows elements 1, 2, 3
    println!("  numbers slice [1..4] = {slice:?}");

    // String literals are slices
    let literal: &str = "I am a string slice";
    println!("  string literal slice length = {}", literal.len());
}
