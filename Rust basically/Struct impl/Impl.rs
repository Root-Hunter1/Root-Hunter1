struct Bank {
    owner: String,
    balance: f64
}

impl Bank {
    fn deposit(&mut self, ammount: f64) {
        self.balance += ammount;
    }

    fn show_balance(&self) {
        println!("balance: {}", self.balance);
    }
}

fn main() {
    let mut account = Bank {
        owner: String::from("kaim"),
        balance: 100.0,
    };

    account.deposit(500.0);
    account.show_balance();
}
