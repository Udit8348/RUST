// Test attributes: `#[test]` marks a test, `#[should_panic]` expects a panic; see `lang/README.md` to run the tests.

#[cfg(test)]
mod tests {
    #[test]
    fn returns_first_element() {
        assert_eq!(first(&[3, 5]), 3);
    }

    #[test]
    #[should_panic]
    fn panics_on_empty_slice() {
        first(&[]);
    }

    fn first(values: &[i32]) -> i32 {
        values[0]
    }
}
