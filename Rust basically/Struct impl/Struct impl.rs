// struct = নিজের ডেটা type বানানো (একসঙ্গে কয়েকটা তথ্য রাখা)
struct Student {
    name: String,
    age: u32,
    marks: f64,
}

// impl = struct-এর জন্য ফাংশন (method) লেখা
impl Student {
    // নতুন Student বানানোর ফাংশন (constructor)
    fn new(name: &str, age: u32, marks: f64) -> Student {
        Student {
            name: String::from(name),
            age,
            marks,
        }
    }

    // &self = শুধু পড়ার জন্য ধার নেওয়া (Borrowing)
    fn show(&self) {
        println!("নাম: {}, বয়স: {}, নম্বর: {}", self.name, self.age, self.marks);
    }

    // &mut self = পরিবর্তন করার অনুমতিসহ ধার নেওয়া (&mut)
    fn add_marks(&mut self, extra: f64) {
        self.marks += extra;
    }

    // পাস করেছে কি না
    fn is_pass(&self) -> bool {
        self.marks >= 33.0
    }
}

fn main() {
    // mut লাগবে, কারণ নিচে add_marks দিয়ে মান বদলাব
    let mut s1 = Student::new("Kimo", 20, 30.0);

    s1.show();
    println!("The pass worked? {}", s1.is_pass());

    s1.add_marks(5.0);

    s1.show();
    println!("The pass worked? {}", s1.is_pass());
}
