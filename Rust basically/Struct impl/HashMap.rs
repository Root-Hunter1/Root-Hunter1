use std::collections::HashMap;

fn main() {
    // ---------- Vec ----------
    let mut marks: Vec<f64> = Vec::new();
    marks.push(80.0);
    marks.push(65.5);
    marks.push(90.0);

    println!("মোট: {} টা", marks.len());
    println!("প্রথমটা: {}", marks[0]);

    // নিরাপদ উপায়: .get() Option ফেরত দেয় (আগের পাঠ মনে আছে?)
    match marks.get(10) {
        Some(m) => println!("পাওয়া গেছে: {}", m),
        None => println!("এই অবস্থানে কিছু নেই"),
    }

    // লুপ দিয়ে সব দেখা (&marks = ধার নেওয়া, তাই marks-এর মালিকানা যায় না)
    let mut total = 0.0;
    for m in &marks {
        total += m;
    }
    println!("যোগফল: {}, গড়: {}", total, total / marks.len() as f64);

    // vec! ম্যাক্রো দিয়ে সংক্ষেপে বানানো
    let names = vec!["Kimo", "Rahim", "Karim"];
    println!("{:?}", names);

    // ---------- HashMap ----------
    let mut scores: HashMap<String, f64> = HashMap::new();
    scores.insert(String::from("Kimo"), 80.0);
    scores.insert(String::from("Rahim"), 65.5);

    // .get() এখানেও Option ফেরত দেয়
    match scores.get("Kimo") {
        Some(s) => println!("Kimo-র নম্বর: {}", s),
        None => println!("পাওয়া যায়নি"),
    }

    // মান বদলানো
    scores.insert(String::from("Kimo"), 95.0); // একই চাবিতে আবার দিলে মান বদলে যায)

    // সব জোড়া দেখা
    for (name, score) in &scores {
        println!("{}: {}", name, score);
    }

    // চাবি আছে কি না
    println!("Karim আছে? {}", scores.contains_key("Karim"));





let mut variables: HashMap<String, f64> = HashMap::new();
variables.insert(String::from("x"), 5.0); // ভাষার "let x = 5" এভাবেই মনে রাখা হব
}
