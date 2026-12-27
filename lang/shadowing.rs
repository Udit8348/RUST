// Shadowing creates a new binding; mutation updates an existing one.

fn main() {
    let value = 1;
    {
        // A new binding can have a different type.
        let value = "inner";
        println!("Inside the block: {value}");
    }
    println!("Outside the block: {value}");

    let value = value + 1;
    println!("After shadowing, back to the original scope: {value}");

    let mut count = 1;
    count += 1;
    println!("After mutation: {count}");
}
