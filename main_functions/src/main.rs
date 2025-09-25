use std::error::Error;
use std::fs::File;
use std::net::IpAddr;

fn main() -> Result<(), Box<dyn Error>> {
    let greeting_file = File::open("hello.txt")?;

    let home: IpAddr = "127.0.0.1"
        .parse()
        .expect("Hardcoded IP value should be valid");

    Ok(())
}
