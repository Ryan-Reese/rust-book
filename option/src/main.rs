fn main() {
    let some_number = Some(5);
    let some_char = Some('e');
    let absent_number: Option<i32> = None;

    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    // let sum = x + y;
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        Some(_) => todo!(),
        None => todo!(),
    }
}
