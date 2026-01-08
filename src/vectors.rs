#[allow(unused)]
use std::mem;

pub fn run() {
    let mut numbers: Vec<i32> = vec![1, 2, 3, 4, 5];
    println!("First: {}, total len: {}", numbers[0], numbers.len());

    // Iterate
    println!("{:?}", numbers);

    // Iterate and print
    for number in numbers.iter() {
        println!("{}", number);
    }

    // Memory
    println!("Memory location: {:p}", numbers.as_ptr());
    println!("Size: {}", mem::size_of_val(&numbers));
    
    // Sum and product
    println!("Sum: {}", numbers.iter().sum::<i32>());
    println!("Product: {}", numbers.iter().product::<i32>());

    // Get a slice
    let slice = &numbers[1..3];
    println!("Slice: {:?}", slice);

    // Assert
    assert_eq!(slice, [2, 3]);
    assert_eq!(numbers, [1, 2, 3, 4, 5]);
    assert_ne!(numbers, [1, 2, 3, 4, 6]);

    // Iterate and Mutate
    for number in numbers.iter_mut() {
        *number *= 2;
    }
    println!("{:?}", numbers);
}