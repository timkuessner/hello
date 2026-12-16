fn main() {
    println!("Hello from zwex!");

    let args: Vec<String> = std::env::args().skip(1).collect();

    if !args.is_empty() {
        println!("Args: {}", args.join(" "));
    }
}
