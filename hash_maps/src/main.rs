use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("blue"), 10);
    scores.insert(String::from("yellow"), 50);

    let team = String::from("blue");
    let score = scores.get(&team).copied().unwrap_or(0);
    println!("{team} has {score} points");

    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    scores.insert(String::from("blue"), 25);
    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    scores.entry(String::from("yellow")).or_insert(100);

    let text: &str = "hello world wonderful world";

    let mut word_count: HashMap<&str, i32> = HashMap::new();

    for word in text.split_whitespace() {
        let count: &mut i32 = word_count.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{word_count:#?}");
}
