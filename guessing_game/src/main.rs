use std::cmp::Ordering; // Used for comparing two values
use std::io; // Import library Input & Ouput (std::library_name)

use rand::prelude::*; // Import module prelude from rand, prelude module contains most commonly used parts of rand

fn main() {
    // Main function of program
    println!("Guess the number!"); // Displaying output on standard output in terminal

    // rand::rng() is function that create particular random number
    // .random_range(1..=100) is method to make random number set from 1 to 100, the format = (start..=end)
    // the type of this variable is a number (i32 32-bit number, meanwhile u32 unsigned 32-bit number and i64 64-bit number), default on i32
    // let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {secret_number}");

    loop {
        println!("Please input your guess.");

        // info: in Rust, variable is immutable
        let mut guess = String::new(); // Creating new variable with mut, so the variable can be mutable
                                       // String::new, creating new empty String for guess variable

        io::stdin() // Calling stdin() function on io module, alternative: std::io::Stdin
            .read_line(&mut guess) // read_line is a method to get input from user, all input is returned to string
            // &mut guess to store input from user to pointer address on variable guess
            .expect("Failed to read line"); // error handling

        // shadowing / reusing guess variable
        // trim() method deleting white spaces and newline character from input
        // parse() method on strings convert to another data type, will ONLY work to valid characters
        // : u32 will annotate the variable type
        // match is used to handling invalid input, with {}, when the input valid (Ok, then return the input to varibale), then if invalid (Err, continue the input from back)
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        // Using match expression, then compare the guess variable with cmp in secret_number variable, also using Ordering with variant (Less, Greater, Equal) and displaying different output that match with
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            // stopping loop after correct guess
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
