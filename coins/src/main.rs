fn main() {
    let mut count = 0;

    let c = Coin::Quarter(UsState::Alabama);
    value_in_cents(&c);

    if let Coin::Quarter(state) = c {
        println!("State quarter from {state:#?}");
    } else {
        count += 1;
    }

    println!("Count is {count}");
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}

impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
        }
    }
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:#?}!");
            25
        }
    }
}

fn describe_state_quarter(coin: Coin) -> Option<String> {
    /*
    if let Coin::Quarter(state) = coin {
        if state.existed_in(1900) {
            Some(format!("{state:?} is pretty old"))
        } else {
            Some(format!("{state:?} is relatively new"))
        }
    } else {
        None
    }
    */

    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old"))
    } else {
        Some(format!("{state:?} is relatively new"))
    }
}
