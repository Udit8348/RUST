//! Unit tests with `#[test]` and `#[should_panic]`.

#[cfg(test)]
mod tests {
    fn value() -> f32 {
        24.5
    }

    fn util() -> usize {
        24
    }

    #[test]
    #[should_panic]
    fn integer_cast_loses_fractional_part() {
        // The cast truncates 24.5 to 24, so this assertion panics.
        assert_eq!(value() as usize as f32, value());
    }

    #[test]
    fn value_returns_float() {
        assert_eq!(value(), 24.5);
    }

    #[test]
    fn util_returns_24() {
        assert_eq!(util(), 24);
    }
}
