// Option: তালিকায় খোঁজা, পাওয়া নাও যেতে পারে
fn find_student(names: &Vec<String>, target: &str) -> Option<usize> {
    for (i, name) in names.iter().enumerate() {
        if name == target {
            return Some(i); // পাওয়া গেছে, অবস্থান ফেরত দিলাম
        }
    }
    None // পাওয়া যায়নি
}

// Result: ভাগ করা, শূন্য দিয়ে ভাগ করলে ভুল
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("শূন্য দিয়ে ভাগ করা যায় না"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    let names = vec![String::from("Kimo"), String::from("Rahim")];

    // Option-কে match দিয়ে সামলানো
    match find_student(&names, "Rahim") {
        Some(i) => println!("পাওয়া গেছে, অবস্থান: {}", i),
        None => println!("পাওয়া যায়নি"),
    }

    // Result-কে match দিয়ে সামলানো
    match divide(10.0, 0.0) {
        Ok(v) => println!("ফল: {}", v),
        Err(e) => println!("ভুল: {}", e),
    }

    // সংক্ষেপে: if let, শুধু Some হলে কিছু করতে চাইলে
    if let Some(i) = find_student(&names, "Kimo") {
        println!("Kimo আছে, অবস্থান: {}", i);
    }
}


error handling-এ এটা খুব কাজে লাগবে✅🎉🎉🎉🎉

fn calculate() -> Result<f64, String> {
    let x = divide(10.0, 2.0)?; // Err হলে এখানেই ফাংশন থেকে বেরিয়ে যাবে
    let y = divide(x, 5.0)?;
    Ok(y)
}
