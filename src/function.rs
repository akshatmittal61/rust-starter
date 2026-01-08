#[allow(unused)]

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn greet(name: &str) -> String {
    "Hello, ".to_owned() + name
}


pub fn run() {
    println!("Hello, world!");
    let result = add(5, 10);
    println!("Result: {}", result);
    let name = "John";
    println!("{}", greet(name));
}