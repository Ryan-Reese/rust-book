#[derive(Debug)]
enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn main() {
    let v: Vec<i32> = Vec::new();

    let mut v = vec![1, 2, 3];
    v.push(4);
    v.push(5);

    let third: &i32 = &v[2];
    println!("The third item is {third}");

    let third: Option<&i32> = v.get(2);

    if let Some(n) = third {
        println!("The third item is {n}");
    }

    for i in &v {
        println!("{i}");
    }

    for i in &mut v {
        *i += 50;
        println!("{i}");
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

    for i in &row {
        println!("{i:?}");
    }
}
