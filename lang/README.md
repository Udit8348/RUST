# Core Language Examples

To compile and run a demo, start in `lang/`:

```sh
mkdir -p target
rustc --edition=2021 shadowing.rs -o target/shadowing && ./target/shadowing
```

To run the unit tests in `testing.rs`:

```sh
mkdir -p target
rustc --edition=2021 --test testing.rs -o target/testing-tests && ./target/testing-tests
```
