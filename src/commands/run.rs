use std::error::Error;

pub fn run(path: &str, label: &str) -> Result<(), Box<dyn Error>> {
    println!("{path} -> {label}");
    Ok(())
}
