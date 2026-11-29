#[allow(dead_code)]
enum Trafficlight {
    Red,
    Green,
    Yellow,
}

fn main() {
    let signal = Trafficlight::Green;

    match signal {
        Trafficlight::Red => println!("stop"),
        Trafficlight::Green => println!("you are ready"),
        Trafficlight::Yellow=> println!("you can go"),
    }
}
