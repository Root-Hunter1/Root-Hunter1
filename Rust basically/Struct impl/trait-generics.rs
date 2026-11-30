use std::fmt::Display;

// ---------- trait ----------
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;

    // ডিফল্ট ফাংশন: চাইলে type নিজে বদলাতে পারবে, না চাইলে এটাই চলবে
    fn describe(&self) -> String {
        format!("{}-এর ক্ষেত্রফল: {:.2}", self.name(), self.area())
    }
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

// impl Trait for Type = এই type চুক্তি মানছে
impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14159 * self.radius * self.radius
    }
    fn name(&self) -> String {
        String::from("বৃত্ত")
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
    fn name(&self) -> String {
        String::from("আয়তক্ষেত্র")
    }
}

// ---------- generic ফাংশন ----------
// T: PartialOrd + Copy মানে T-কে তুলনা করা যেতে হবে এবং কপি করা যেতে হবে
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut max = list[0]; // খালি তালিকা দিলে panic করবে
    for &item in list {
        if item > max {
            max = item;
        }
    }
    max
}

// T: Display মানে T-কে println-এ ছাপা যেতে হবে
fn print_all<T: Display>(items: &[T]) {
    for item in items {
        println!("-> {}", item);
    }
}

// ---------- generic struct ----------
struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    fn new() -> Stack<T> {
        Stack { items: Vec::new() }
    }
    fn push(&mut self, item: T) {
        self.items.push(item);
    }
    fn pop(&mut self) -> Option<T> {
        self.items.pop() // Option আগেই শিখেছেন
    }
    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

fn main() {
    // trait ব্যবহার
    let c = Circle { radius: 2.0 };
    let r = Rectangle { width: 3.0, height: 4.0 };
    println!("{}", c.describe());
    println!("{}", r.describe());

    // generic ফাংশন: একই কোড i32 আর f64 দুটোতেই চলে
    println!("সবচেয়ে বড় (i32): {}", largest(&[3, 7, 2]));
    println!("সবচেয়ে বড় (f64): {}", largest(&[1.5, 0.3, 9.1]));
    print_all(&["Kimo", "Rahim"]);

    // generic struct: একই Stack সংখ্যা আর লেখা দুটোই রাখতে পারে
    let mut s: Stack<i32> = Stack::new();
    s.push(10);
    s.push(20);
    println!("pop: {:?}", s.pop()); // Some(20)
    println!("pop: {:?}", s.pop()); // Some(10)
    println!("pop: {:?}", s.pop()); // None
    println!("খালি? {}", s.is_empty());

    let mut words: Stack<String> = Stack::new();
    words.push(String::from("hello"));
    println!("{:?}", words.pop());
}
