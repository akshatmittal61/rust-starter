pub fn run() {
    let dice = 1;
    match dice {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("Three"),
        4 => println!("Four"),
        5 => println!("Five"),
        6 => println!("Six"),
        _ => println!("Unknown"),
    }

    let mut count = 5;
    loop {
        println!("{}", count);
        count -= 1;
    }
}