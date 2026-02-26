// Example: Error Handling — Option, Result, the ? operator, custom errors

use std::fmt;
use std::num::ParseIntError;

// --- Custom error type ---

#[derive(Debug)]
enum AppError {
    ParseError(ParseIntError),
    NegativeNumber(i32),
    DivisionByZero,
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::ParseError(e)     => write!(f, "parse error: {e}"),
            AppError::NegativeNumber(n) => write!(f, "negative number not allowed: {n}"),
            AppError::DivisionByZero    => write!(f, "division by zero"),
        }
    }
}

// Automatic conversion from ParseIntError into AppError
impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::ParseError(e)
    }
}

// --- Functions that return Result / Option ---

fn parse_positive(s: &str) -> Result<u32, AppError> {
    let n: i32 = s.parse()?;   // ? converts ParseIntError → AppError via From
    if n < 0 {
        Err(AppError::NegativeNumber(n))
    } else {
        Ok(n as u32)
    }
}

fn safe_divide(a: f64, b: f64) -> Result<f64, AppError> {
    if b == 0.0 {
        Err(AppError::DivisionByZero)
    } else {
        Ok(a / b)
    }
}

// Returns None when the element is not found
fn find_first_even(numbers: &[i32]) -> Option<i32> {
    numbers.iter().copied().find(|&n| n % 2 == 0)
}

// Chains Option methods
fn double_first_even(numbers: &[i32]) -> Option<i32> {
    find_first_even(numbers).map(|n| n * 2)
}

fn main() {
    println!("=== Error Handling ===\n");

    // --- Option ---
    println!("--- Option ---");
    let odds  = vec![1, 3, 5, 7];
    let evens = vec![1, 3, 4, 7];

    match find_first_even(&odds) {
        Some(n) => println!("  first even in odds  = {n}"),
        None    => println!("  no even number in odds"),
    }
    if let Some(n) = find_first_even(&evens) {
        println!("  first even in evens = {n}");
    }

    // unwrap_or provides a default value
    let result = find_first_even(&odds).unwrap_or(-1);
    println!("  unwrap_or default = {result}");

    // Option chaining
    println!("  doubled first even in evens = {:?}", double_first_even(&evens));
    println!("  doubled first even in odds  = {:?}", double_first_even(&odds));

    // --- Result ---
    println!("\n--- Result ---");
    let inputs = ["42", "-7", "abc", "100"];
    for input in &inputs {
        match parse_positive(input) {
            Ok(n)  => println!("  parse_positive(\"{input}\") = Ok({n})"),
            Err(e) => println!("  parse_positive(\"{input}\") = Err({e})"),
        }
    }

    // --- Result combinators ---
    println!("\n--- Result combinators ---");
    let doubled: Result<u32, _> = parse_positive("21").map(|n| n * 2);
    println!("  21 * 2 = {:?}", doubled);

    let chained = parse_positive("5")
        .and_then(|n| safe_divide(100.0, n as f64).map(|r| r as u32));
    println!("  100 / 5 = {:?}", chained);

    // unwrap_or_else for lazy defaults
    let safe = parse_positive("bad").unwrap_or(0);
    println!("  unwrap_or_else on error = {safe}");

    // --- Division by zero ---
    println!("\n--- Division ---");
    println!("  10 / 2  = {:?}", safe_divide(10.0, 2.0));
    println!("  10 / 0  = {:?}", safe_divide(10.0, 0.0));
}
