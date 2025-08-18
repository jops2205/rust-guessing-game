use std::io::{stdin};
use std::cmp::Ordering::{Less, Greater, Equal};
use rand::{random_range};

fn main() {
    println!("What's the secret number? (1-100)");

    let secret_number: u8 = random_range(1..=100);
 
    loop {
        println!("Enter your guess:");

        let mut guess: String = String::new();
    
        stdin()
            .read_line(&mut guess)
            .expect("Failed to read input.");
    
        let guess: u8 = match guess.trim().parse() {
            Ok(number) => number,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            },
        };

        println!("You guessed: {guess}");
    
        match guess.cmp(&secret_number) {
            Less => println!("Too small! Try a bigger number."),
            Greater => println!("Too big! Try a smaller number."),
            Equal => {
                println!("Congratulations! You guessed the number!");
                break;
            },
        }
    }

}
