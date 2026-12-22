use rand;
use std::cmp::Ordering;
use std::io::{self};

fn main() {
    let secret_number = rand::random_range(1..=100);

    loop {
        println!("Guess a number: ");
        let mut guess: String = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("failed to read user input");

        let guess: u32 = match guess.trim().parse(){
            Ok(num) => num,
            Err(err) => {
                println!("Please enter a valid input.");
                continue;
            }
        };
        println!("You guessed {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Equal =>{
              println!("WON\n");
              break  
            } 
            Ordering::Greater => println!("Greater, Try again\n"),
            Ordering::Less => println!("Small, Try again\n"),
        };
    }
}
