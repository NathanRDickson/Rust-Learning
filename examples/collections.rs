// Example: Collections — Vec, HashMap, iterators, and closures

use std::collections::HashMap;

fn main() {
    println!("=== Collections, Iterators & Closures ===\n");

    // ------------------------------------------------------------------ Vec --
    println!("--- Vec ---");
    let mut numbers: Vec<i32> = Vec::new();
    for i in 1..=5 {
        numbers.push(i * 10);
    }
    println!("  numbers = {numbers:?}");

    numbers.push(60);
    let popped = numbers.pop();
    println!("  after pop ({popped:?}): {numbers:?}");

    // Vec with initial values
    let fruits = vec!["apple", "banana", "cherry", "date"];
    println!("  fruits = {fruits:?}");
    println!("  fruits[1] = {}", fruits[1]);

    // Slicing
    let slice = &fruits[1..3];
    println!("  slice [1..3] = {slice:?}");

    // --------------------------------------------------------------- HashMap --
    println!("\n--- HashMap ---");
    let mut scores: HashMap<&str, u32> = HashMap::new();
    scores.insert("Alice", 95);
    scores.insert("Bob",   87);
    scores.insert("Carol", 92);

    // entry API: insert only when absent
    scores.entry("Dave").or_insert(88);
    scores.entry("Alice").or_insert(0); // Alice already exists; no change

    println!("  scores = {scores:?}");

    // Lookup
    if let Some(score) = scores.get("Alice") {
        println!("  Alice's score = {score}");
    }
    println!("  Eve's score   = {:?}", scores.get("Eve")); // None

    // Mutating via entry
    let text = "hello world hello rust world hello";
    let mut word_count: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        let count = word_count.entry(word).or_insert(0);
        *count += 1;
    }
    let mut word_vec: Vec<_> = word_count.iter().collect();
    word_vec.sort_by_key(|&(word, _)| *word);
    println!("\n  Word counts in \"{text}\":");
    for (word, count) in &word_vec {
        println!("    {word}: {count}");
    }

    // ----------------------------------------------------------- Iterators --
    println!("\n--- Iterators ---");
    let nums = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // map + filter + collect
    let even_squares: Vec<i32> = nums.iter()
        .filter(|&&n| n % 2 == 0)
        .map(|&n| n * n)
        .collect();
    println!("  even squares = {even_squares:?}");

    // sum and product
    let total: i32 = nums.iter().sum();
    let product: i64 = (1_i64..=5).product();
    println!("  sum 1..=10   = {total}");
    println!("  product 1..5 = {product}");

    // fold (generalized reduce)
    let concat = ["Rust", "is", "fast"]
        .iter()
        .fold(String::new(), |mut acc, &word| {
            if !acc.is_empty() { acc.push(' '); }
            acc.push_str(word);
            acc
        });
    println!("  fold concat  = \"{concat}\"");

    // any / all
    let has_negative = nums.iter().any(|&n| n < 0);
    let all_positive = nums.iter().all(|&n| n > 0);
    println!("  any negative = {has_negative}");
    println!("  all positive = {all_positive}");

    // chain two iterators
    let a = [1, 2, 3];
    let b = [4, 5, 6];
    let chained: Vec<i32> = a.iter().chain(b.iter()).copied().collect();
    println!("  chained      = {chained:?}");

    // zip
    let names  = ["Alice", "Bob", "Carol"];
    let points = [10_u32, 20, 30];
    let zipped: Vec<_> = names.iter().zip(points.iter()).collect();
    println!("  zipped       = {zipped:?}");

    // ----------------------------------------------------------- Closures --
    println!("\n--- Closures ---");

    // Closures capture their environment
    let threshold = 5;
    let above_threshold: Vec<i32> = nums.iter()
        .copied()
        .filter(|&n| n > threshold)
        .collect();
    println!("  above {threshold}     = {above_threshold:?}");

    // Storing a closure in a variable
    let multiply = |x: i32, y: i32| x * y;
    println!("  multiply(3, 7) = {}", multiply(3, 7));

    // Higher-order function: accepts a closure
    fn apply_twice<F: Fn(i32) -> i32>(f: F, value: i32) -> i32 {
        f(f(value))
    }
    let double = |n| n * 2;
    println!("  apply_twice(double, 3) = {}", apply_twice(double, 3));

    // Returning a closure from a function (must be boxed)
    fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
        move |x| x + n
    }
    let add10 = make_adder(10);
    println!("  add10(5)  = {}", add10(5));
    println!("  add10(25) = {}", add10(25));
}
