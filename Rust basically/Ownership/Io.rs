use std::io;

fn main() {
    println!("waht is your name: ");

    let mut name = String::new();

    io::stdin()
        .read_line(&mut name)
        .expect("error try again");
    println!("your are: {}", name.trim());
}
