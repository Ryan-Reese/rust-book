fn main() {
    let condition = true;
    let number = if condition { 3 } else { 6 };

    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }

    println!("The value of the number is {number}");
}
