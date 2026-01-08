#[allow(unused)]

pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    println!("{:?}", args);
    let command = args[1].clone();
    match command.as_str() {
        "hello" => println!("Hello, world!"),
        "help" => println!("Help"),
        _ => println!("Unknown command"),
    }
}