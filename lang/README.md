# Core Language Examples

> Polished and focused `.rs` file per topic.

**Onetime Setup**
```sh
mkdir -p target # one-time
```

**Run a demo**
```sh
rustc --edition=2024 my_main.rs -o target/my_main && ./target/my_main
```

**Run the tests marked with `#[test]`**
```sh
rustc --edition=2024 --test testing.rs -o target/testing-tests && ./target/testing-tests
```
