fn main() {
    let mut s = String::from("this is a sequence of words");

    let mut first = first_word(&s);

    println!("s = {s}");
    println!("first word = {first}");

    let s1 = "hello world";

    first = first_word(&s1);
    println!("first word = {first}");

    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];
    assert_eq!(slice, &[2, 3]);
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }

    &s[..]
}
