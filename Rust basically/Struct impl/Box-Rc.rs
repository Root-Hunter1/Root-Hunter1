use std::rc::Rc;

// ---------- Box: সাধারণ ব্যবহার ----------
fn box_basic() {
    let b = Box::new(5); // 5 এখন heap-এ
    println!("Box-এর ভেতরের মান: {}", *b); // * দিয়ে ভেতরের মান পাওয়া যায়
}

// ---------- Box: কেন দরকার ----------
// Box না দিলে compiler বলবে: recursive type has infinite size
// কারণ Add-এর ভেতরে Expr, তার ভেতরে আবার Expr... এভাবে আকার অসীম হয়ে যায়
// Box-এ রাখলে ভেতরে শুধু একটা পয়েন্টার থাকে, যার আকার নির্দিষ্ট
enum Expr {
    Number(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

fn eval(e: &Expr) -> f64 {
    match e {
        Expr::Number(n) => *n,
        Expr::Add(l, r) => eval(l) + eval(r),
        Expr::Mul(l, r) => eval(l) * eval(r),
    }
}

// ---------- Rc: একাধিক মালিক ----------
fn rc_basic() {
    let a = Rc::new(String::from("shared data"));
    println!("মালিক: {}", Rc::strong_count(&a)); // 1

    let b = Rc::clone(&a); // ডেটা কপি হয় না, শুধু গণনা বাড়ে
    let c = Rc::clone(&a);
    println!("মালিক: {}", Rc::strong_count(&a)); // 3

    {
        let _d = Rc::clone(&a);
        println!("ভেতরের ব্লকে মালিক: {}", Rc::strong_count(&a)); // 4
    } // _d এখানে শেষ

    println!("ব্লকের পরে মালিক: {}", Rc::strong_count(&a)); // 3
    println!("{} {} {}", a, b, c); // তিনজনই একই ডেটা পড়ছে
}

fn main() {
    box_basic();

    // AST বানানো: 2 + 3 * 4
    let ast = Expr::Add(
        Box::new(Expr::Number(2.0)),
        Box::new(Expr::Mul(
            Box::new(Expr::Number(3.0)),
            Box::new(Expr::Number(4.0)),
        )),
    );
    println!("2 + 3 * 4 = {}", eval(&ast)); // 14

    rc_basic();
}
