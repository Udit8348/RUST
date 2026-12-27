# Rust language demos

Keep one `.rs` file per topic, with a small `fn main()` in each file. No Cargo package is needed.

To compile and run a demo, start in `lang/`:

```sh
mkdir -p target
rustc --edition=2021 shadowing.rs -o target/shadowing && ./target/shadowing
```

For a new demo, add a file such as `borrowing.rs` and replace `shadowing` with `borrowing` in the command. The repository's `target/` ignore rule keeps the generated executables out of Git.
