/*
================================================================================
                       
                         COMPLETE RUST LANGUAGE COURSE
                        BASIC → INTERMEDIATE → ADVANCED
                       (Learn by reading COMMENTS + CODE)
                 
================================================================================
*/

use std::fs::File;
use std::io::{Write, Read};
use std::thread;
use std::time::Duration;
use std::collections::{HashMap, HashSet};

// =============================================================================
//                                  MAIN
// =============================================================================
fn main() {

    println!("========= RUST FULL COURSE START =========\n");

    // -------------------------------------------------------------------------
    // 1️⃣ VARIABLES & DATA TYPES
    // -------------------------------------------------------------------------

    let name = "Bhanu";          // immutable by default
    let age: i32 = 18;           // signed 32-bit integer
    let marks: f64 = 88.75;      // 64-bit float
    let grade: char = 'A';       // char
    let is_student: bool = true; // boolean

    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Marks: {}", marks);
    println!("Grade: {}", grade);
    println!("Is Student: {}", is_student);

    // mutable variable
    let mut counter = 1;
    counter += 1;

    // -------------------------------------------------------------------------
    // 2️⃣ OPERATORS
    // -------------------------------------------------------------------------
    let a = 10;
    let b = 3;

    println!("\nOperators:");
    println!("{}", a + b);
    println!("{}", a - b);
    println!("{}", a * b);
    println!("{}", a / b);
    println!("{}", a > b);

    // -------------------------------------------------------------------------
    // 3️⃣ CONDITIONALS
    // -------------------------------------------------------------------------
    if marks >= 90.0 {
        println!("Excellent");
    } else if marks >= 60.0 {
        println!("Good");
    } else {
        println!("Fail");
    }

    // match (like switch)
    match grade {
        'A' => println!("Top Grade"),
        'B' => println!("Average"),
        _ => println!("Needs Improvement"),
    }

    // -------------------------------------------------------------------------
    // 4️⃣ LOOPS
    // -------------------------------------------------------------------------
    println!("\nFor Loop:");
    for i in 1..6 {
        print!("{} ", i);
    }

    println!("\n\nWhile Loop:");
    let mut i = 1;
    while i <= 3 {
        println!("{}", i);
        i += 1;
    }

    // loop (infinite)
    let mut j = 0;
    loop {
        if j == 2 { break; }
        println!("Loop: {}", j);
        j += 1;
    }

    // -------------------------------------------------------------------------
    // 5️⃣ ARRAYS & VECTORS
    // -------------------------------------------------------------------------
    let arr = [10, 20, 30, 40];
    println!("\nArray: {:?}", arr);

    let mut vec = vec![1, 2, 3];
    vec.push(4);
    println!("Vector: {:?}", vec);

    // -------------------------------------------------------------------------
    // 6️⃣ FUNCTIONS
    // -------------------------------------------------------------------------
    println!("\nAdd: {}", add(5, 10));
    println!("Factorial: {}", factorial(5));

    // -------------------------------------------------------------------------
    // 7️⃣ OWNERSHIP & BORROWING (CORE RUST CONCEPT)
    // -------------------------------------------------------------------------
    let s1 = String::from("Hello");
    let s2 = &s1; // borrow reference

    println!("Borrowed: {}", s2);

    // -------------------------------------------------------------------------
    // 8️⃣ STRUCTS
    // -------------------------------------------------------------------------
    let mut student = Student {
        name: String::from("Bhanu"),
        age: 20,
    };

    student.display();
    student.birthday();

    // -------------------------------------------------------------------------
    // 9️⃣ ENUMS
    // -------------------------------------------------------------------------
    let payment = Payment::UPI(1000);
    process_payment(payment);

    // -------------------------------------------------------------------------
    // 🔟 HASHMAP & HASHSET
    // -------------------------------------------------------------------------
    let mut map = HashMap::new();
    map.insert(1, "One");
    map.insert(2, "Two");

    println!("\nHashMap:");
    for (k, v) in &map {
        println!("{} -> {}", k, v);
    }

    let mut set = HashSet::new();
    set.insert(1);
    set.insert(2);
    set.insert(2);

    println!("HashSet: {:?}", set);

    // -------------------------------------------------------------------------
    // 1️⃣1️⃣ ERROR HANDLING (Result)
    // -------------------------------------------------------------------------
    match divide(10, 0) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }

    // -------------------------------------------------------------------------
    // 1️⃣2️⃣ FILE HANDLING
    // -------------------------------------------------------------------------
    let mut file = File::create("demo.txt").unwrap();
    file.write_all(b"Hello from Rust file handling").unwrap();

    let mut file = File::open("demo.txt").unwrap();
    let mut contents = String::new();
    file.read_to_string(&mut contents).unwrap();
    println!("\nFile Content:\n{}", contents);

    // -------------------------------------------------------------------------
    // 1️⃣3️⃣ CLOSURES
    // -------------------------------------------------------------------------
    let multiply = |x: i32, y: i32| x * y;
    println!("\nClosure Result: {}", multiply(3, 4));

    // -------------------------------------------------------------------------
    // 1️⃣4️⃣ THREADS (CONCURRENCY)
    // -------------------------------------------------------------------------
    println!("\nThreads:");
    let handle = thread::spawn(|| {
        thread::sleep(Duration::from_secs(1));
        println!("Thread executed");
    });

    handle.join().unwrap();

    // -------------------------------------------------------------------------
    // 1️⃣5️⃣ GENERICS
    // -------------------------------------------------------------------------
    println!("\nGeneric Function: {}", generic_add(5, 6));

    println!("\n========= RUST FULL COURSE END =========");
}

// =============================================================================
//                              FUNCTIONS
// =============================================================================
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn factorial(n: u32) -> u32 {
    if n == 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}

// Error handling with Result
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

// =============================================================================
//                              STRUCTS & METHODS
// =============================================================================
struct Student {
    name: String,
    age: u32,
}

impl Student {
    fn display(&self) {
        println!("Student: {}, {}", self.name, self.age);
    }

    fn birthday(&mut self) {
        self.age += 1;
        println!("After Birthday: {}", self.age);
    }
}

// =============================================================================
//                              ENUMS
// =============================================================================
enum Payment {
    UPI(u32),
    Card(u32),
}

fn process_payment(payment: Payment) {
    match payment {
        Payment::UPI(amount) => println!("Paid via UPI: {}", amount),
        Payment::Card(amount) => println!("Paid via Card: {}", amount),
    }
}

// =============================================================================
//                              GENERICS
// =============================================================================
fn generic_add<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
    a + b
}
