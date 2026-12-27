/*
    This won't compile: `main` must return a type that implements
    `std::process::Termination`, and `f32` doesn't.

    fn main() -> f32 {
        24.5
    }
*/

use std::process::ExitCode;

fn main() -> ExitCode {
    println!("value = {}, util = {}", value(), util());
    ExitCode::SUCCESS
}

fn value() -> f32 {
    24.5
}

fn util() -> usize {
    24
}
