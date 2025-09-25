use std::io;

fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);

    let (_, y, _) = tup;

    let first_value = tup.0;

    println!("The second value is {y}");

    println!("The first value is {first_value}");

    let a: [i32; 5] = [3; 5];

    println!("The first value is {}", a[0]);

    println!("Please enter an array index");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line!");

    let index: usize = index.trim().parse().expect("Please input an integer index");

    let element = a[index];

    println!("The value at index {index} is {element}");
}
