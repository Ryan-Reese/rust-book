fn main() {
    let mut s = String::from("hello");
    s.push_str(", world");
    takes_ownership(s);

    // println!("{s1}");

    let x = 5;
    makes_copy(x);

    println!("{x}");

    let s1 = gives_ownership();

    let s2 = String::from("hello");

    let s3 = takes_and_gives_back(s2);

    println!("{s1}");
    println!("{s3}");
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}

fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string
}

fn takes_and_gives_back(some_string: String) -> String {
    some_string
}

fn makes_copy(some_int: i32) {
    println!("{some_int}");
}
