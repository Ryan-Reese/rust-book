fn main() {
    let point = Point { x: 5, y: 5.0 };
    println!("x-coordinate is {}", point.get_x());
}

struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn get_x(&self) -> &T {
        &self.x
    }
}
