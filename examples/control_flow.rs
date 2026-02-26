// Example: Control Flow — if/else, loop, while, for, match

fn classify_number(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}

fn day_name(day: u8) -> &'static str {
    match day {
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        7 => "Sunday",
        _ => "unknown",
    }
}

fn main() {
    println!("=== Control Flow ===\n");

    // --- if / else as an expression ---
    let number = 7;
    let description = classify_number(number);
    println!("if/else: {number} is {description}");

    // if can be used on the right-hand side of a let
    let is_even = if number % 2 == 0 { "even" } else { "odd" };
    println!("if expr: {number} is {is_even}");

    // --- loop with a return value ---
    println!("\n--- loop ---");
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2;  // break carries a value out of the loop
        }
    };
    println!("loop ran {counter} times, result = {result}");

    // --- while ---
    println!("\n--- while ---");
    let mut n = 1;
    while n < 32 {
        print!("{n} ");
        n *= 2;
    }
    println!();

    // --- for over a range ---
    println!("\n--- for (range) ---");
    for i in 1..=5 {
        print!("{i} ");
    }
    println!();

    // --- for over a collection ---
    println!("\n--- for (slice) ---");
    let fruits = ["apple", "banana", "cherry"];
    for fruit in &fruits {
        println!("  fruit: {fruit}");
    }

    // --- for with enumerate ---
    println!("\n--- for with enumerate ---");
    for (i, fruit) in fruits.iter().enumerate() {
        println!("  [{i}] {fruit}");
    }

    // --- match ---
    println!("\n--- match ---");
    for day in 1..=7 {
        println!("  Day {day} = {}", day_name(day));
    }

    // match with binding and guard
    println!("\n--- match with guard ---");
    let pair = (2, -2);
    match pair {
        (x, y) if x == y  => println!("  equal:    ({x}, {y})"),
        (x, y) if x == -y => println!("  opposite: ({x}, {y})"),
        (x, y)            => println!("  other:    ({x}, {y})"),
    }

    // --- while let ---
    println!("\n--- while let ---");
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();
}
