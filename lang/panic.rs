// `unwrap` and `expect` extract `Some` or `Ok`, but panic on `None` or `Err`.

use std::ffi::OsStr;
use std::process::ExitCode;

fn main() -> ExitCode {
    // A missing argument gets a default; an invalid argument stays an error. See the trace below.
    let count = std::env::args_os()
        .nth(1)
        .map(|arg| parse_count(&arg))
        .unwrap_or_else(|| Ok(default_count()));

    match count {
        Ok(count) => {
            println!("Count: {count}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Invalid count: {error}");
            ExitCode::FAILURE
        }
    }
}

fn default_count() -> u32 {
    // Unlike unwrap, expect explains which assumption failed.
    "10".parse().expect("hardcoded count should be a valid u32")
}

fn parse_count(arg: &OsStr) -> Result<u32, &'static str> {
    // Convert None into a useful error, then propagate it with `?`.
    let text = arg.to_str().ok_or("expected UTF-8")?;
    text.parse().map_err(|_| "expected a valid u32")
}

#[cfg(test)]
mod tests {
    use super::{OsStr, parse_count};

    #[test]
    fn parses_known_input() {
        let args = [OsStr::new("7")];
        // For this fixed fixture, the failing test and line are enough context.
        let arg = args.into_iter().next().unwrap();
        assert_eq!(parse_count(arg).unwrap(), 7);
    }
}

// Trace of the argument chain:
// `nth(1)` finds the first user argument: Some(arg) if present, None if missing.
// `map` parses only Some(arg), producing an Option<Result<u32, &str>>.
// `unwrap_or_else` replaces only the outer None. An inner Err still reaches `match`.
//
// Missing: None         -> None       -> Ok(10)
// Valid:   Some("7")    -> Some(Ok(7)) -> Ok(7)
// Invalid: Some("nope") -> Some(Err)   -> Err
//
// Inside parse_count, `ok_or(...)?` turns a non-UTF-8 argument into an early Err.
// The panicking calls are reserved for the hardcoded default and the test fixture.
