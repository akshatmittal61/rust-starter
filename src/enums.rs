#[allow(unused)]

enum Message {
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
    Quit,
}

impl Message {
    fn call(&self) {
        match self {
            Message::Move { x, y } => println!("Move to ({}, {})", x, y),
            Message::Write(msg) => println!("Write: {}", msg),
            Message::ChangeColor(r, g, b) => println!("Change color to ({}, {}, {})", r, g, b),
            Message::Quit => println!("Quiting {}", '\u{1F529}'),
        }
    }
}

pub fn run() {
    // Normal usage
    // let msg = Message::Move { x: 1, y: 2 };
    // msg.call();

    // Method call
    Message::Move { x: 1, y: 2 }.call();
    Message::Write("Hello".to_string()).call();
    Message::ChangeColor(1, 2, 3).call();
    Message::Quit.call();
}