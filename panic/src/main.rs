use std::fs::File;
use std::io::ErrorKind;

fn main() {
    // panic!("crash and burn");

    // let v: Vec<i32> = vec![1, 2, 3];
    // v[99];
    //
    //
    let greeting_file_result = File::open("hello.txt");
    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(err) => match err.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(file) => file,
                Err(err) => panic!("Failed to create file {err:#?}"),
            },
            _ => panic!("Error: {err:#?}"),
        },
    };

    let greeting_file = File::open("hello.txt").unwrap_or_else(|err| {
        if err.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|err| {
                panic!("Failed to create file {err:#?}");
            })
        } else {
            panic!("Error: {err:#?}");
        }
    });

    let greeting_file = File::open("hello.txt").unwrap();

    let greeting_file =
        File::open("hello.txt").expect("hello.txt should be included in this project");
}
