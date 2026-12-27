// Return an explicit exit status from `main`.

use std::process::ExitCode;

fn main() -> ExitCode {
    ExitCode::SUCCESS
}

// This won't compile: `f32` doesn't implement `std::process::Termination`.

// fn main() -> f32 {
//     24.5
// }
