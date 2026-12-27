mod guessing_game;

fn main() {
    match std::env::args_os().nth(1) {
        None => println!("hello, worl"),
        Some(name) if name == "guessing_game" => guessing_game::run(),
        Some(name) => eprintln!("Unknown demo: {}", name.to_string_lossy()),
    }
}
