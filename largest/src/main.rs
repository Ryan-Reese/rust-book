use std::cmp::PartialOrd;
fn main() {
    let number_list = vec![34, 50, 25, 100, 65];
    let largest = get_largest(&number_list);

    println!("The largest number is {largest}");
}

fn get_largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}
