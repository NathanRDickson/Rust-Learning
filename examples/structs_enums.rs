// Example: Structs, Enums, impl blocks, and Pattern Matching

use std::fmt;

// --- Structs ---

#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    // Associated function (constructor)
    fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }

    // Method
    fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// Tuple struct
#[derive(Debug)]
struct Color(u8, u8, u8);

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rgb({}, {}, {})", self.0, self.1, self.2)
    }
}

// Unit struct
struct Marker;

// --- Enums ---

#[derive(Debug)]
enum Direction {
    North,
    South,
    East,
    West,
}

// Enum with data variants
#[derive(Debug)]
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius }            => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height }  => width * height,
            Shape::Triangle { base, height }    => 0.5 * base * height,
        }
    }

    fn name(&self) -> &str {
        match self {
            Shape::Circle    { .. } => "Circle",
            Shape::Rectangle { .. } => "Rectangle",
            Shape::Triangle  { .. } => "Triangle",
        }
    }
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (area = {:.2})", self.name(), self.area())
    }
}

fn main() {
    println!("=== Structs & Enums ===\n");

    // --- Structs ---
    println!("--- Structs ---");
    let p1 = Point::new(0.0, 0.0);
    let p2 = Point::new(3.0, 4.0);
    println!("p1 = {p1}");
    println!("p2 = {p2}");
    println!("distance p1→p2 = {:.2}", p1.distance_to(&p2));

    // Struct update syntax
    let p3 = Point { x: 1.0, ..p2 };
    println!("p3 (update syntax) = {p3:?}");

    let red = Color(255, 0, 0);
    println!("\nColor: {red}  (debug: {red:?})");

    let _marker = Marker;   // unit struct — no fields, used as a tag

    // --- Enums ---
    println!("\n--- Enums ---");
    let dir = Direction::North;
    println!("Direction: {dir:?}");

    let dirs = [Direction::North, Direction::South, Direction::East, Direction::West];
    for d in &dirs {
        let label = match d {
            Direction::North => "↑",
            Direction::South => "↓",
            Direction::East  => "→",
            Direction::West  => "←",
        };
        println!("  {d:?} {label}");
    }

    // --- Enum with data variants ---
    println!("\n--- Shapes ---");
    let shapes: Vec<Shape> = vec![
        Shape::Circle    { radius: 5.0 },
        Shape::Rectangle { width: 4.0, height: 6.0 },
        Shape::Triangle  { base: 3.0, height: 8.0 },
    ];

    for shape in &shapes {
        println!("  {shape}");
    }

    // --- if let for concise single-variant matching ---
    println!("\n--- if let ---");
    if let Shape::Circle { radius } = &shapes[0] {
        println!("First shape is a circle with radius {radius}");
    }
}
