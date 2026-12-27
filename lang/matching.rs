// `match` tries cases in order, and the compiler enforces that every scenario is covered.

fn main() {
    for input in ["0", "7", "42", "oops"] {
        let category = match input.parse::<u8>() {
            Ok(0) => "zero",
            Ok(1..=9) => "one digit",
            Ok(_) => "two or more digits",
            Err(_) => "not a u8",
        };
        println!("{input}: {category}");
    }
}
