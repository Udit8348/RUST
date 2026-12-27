// The inner attribute (`#![...]`) forbids unsafe code crate-wide; outer attributes (`#[...]`) apply to what they annotate.
#![forbid(unsafe_code)]

fn main() {
    println!("Derived Debug: {:?}", Marker);

    #[cfg(debug_assertions)]
    println!("This line is compiled only when debug assertions are enabled.");
}

#[derive(Debug)]
struct Marker;
