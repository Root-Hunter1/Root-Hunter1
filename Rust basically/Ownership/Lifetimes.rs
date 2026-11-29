// এখানে <'a> দিয়ে বোঝানো হচ্ছে যে x, y এবং রিটার্ন ভ্যালু—তিনটিরই জীবনকাল সমান হতে হবে
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    let text1 = String::from("Hello");
    let text2 = String::from("Nm");

    let result = longest(&text1, &text2);
    println!("The largest piece of writing is: {}", result);
}
