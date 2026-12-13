use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::rng().random_range(1..=100);
    //! generate random number between 1-100

    //println!("The secret number is: {secret_number}");

    loop {
        println!("Please input your guess.");

        let mut guess = String::new();
        //! variable to store the guessed number in string

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        //! to read the use input and put it to guess variable using references & and then to return "Failed to read line" when it failed to read the line

        let guess: u32 = guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        //! convert guess var from string to unsigned 32 integer using .parse() if parse failed continue, if yes return number

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
        //! compare the guess variable with reference "&" if it's smaller, bigger or the same to guessed number
    }
}