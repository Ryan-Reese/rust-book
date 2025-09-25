fn main() {
    let mut user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@emample.com"),
        sign_in_count: 1,
    };

    println!("{}", user1.username);

    user1.username = String::from("anotheremail@example.com");

    println!("{}", user1.email);

    let mut user2 = User {
        email: String::from("another@emample.com"),
        ..user1
    };

    println!("{}", user1.email);
    // println!("{}", user1.username);
    //
    struct Color(i32, i32, i32);
    struct Point(i32, i32, i32);

    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    println!("{}", black.1);

    struct AlwaysEqual;

    let subject = AlwaysEqual;
}

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        email,
        username,
        sign_in_count: 1,
    }
}
