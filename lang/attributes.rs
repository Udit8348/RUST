//! A `//!` doc comment is shorthand for an inner `#![doc = ...]` attribute.

// An outer attribute (`#[...]`) applies to the item that follows it.
// `derive` asks the compiler to generate a `Debug` implementation.
#[derive(Debug)]
struct Point(i32, i32);

// `cfg` includes this function only when debug assertions are enabled.
#[cfg(debug_assertions)]
fn print_debug_note() {
    println!("Debug assertions are enabled.");
}

fn main() {
    let origin = Point(0, 0);
    println!("Derived Debug: {origin:?}");
    println!("Coordinates: ({}, {})", origin.0, origin.1);

    // Guard the call with the same condition as the function.
    #[cfg(debug_assertions)]
    print_debug_note();
}
