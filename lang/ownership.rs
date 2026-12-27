// Borrowing reads a value without taking ownership; cloning makes an independent copy.

fn main() {
    let mut name = String::from("Udit");

    let borrowed = &name;
    println!("Borrow: {borrowed}");

    let mut copy = name.clone();
    copy.push_str(" Subramanya");
    println!("Clone: {copy}; original: {name}");

    name.push_str(" Subramanya");
    println!("Mutate original: {name}");
}
