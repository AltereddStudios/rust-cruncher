use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main_menu() {
    // introduce auto numbering for array components later
    let menu_options: [&str; 7] = [
        "1. Number guessing game",
        "2. Current date and time",
        "3. Time since you were born",
        "4. Dice rolling simulator",
        "5. Fibbonacci number picker",
        "6. String reverser",
        "7. Exit",
    ];

    for option in menu_options {
        println!("{}", option);
    }
}

fn main_menu_input() -> i32 {
    loop {
        main_menu();
        println!("\nSelect an option: ");

        let mut menu_selection = String::new();

        io::stdin()
            .read_line(&mut menu_selection)
            .expect("Failed to reach line");

        match menu_selection.trim().parse() {
            Ok(num) => return num,
            Err(_) => println!("Invalid input\n"),
        };
    }
}

fn guessing_game() {
    println!("");
    println!("Welcome to the number guessing game!");
    println!("Your goal is to correctly guess the number between 1 and 100!");

    let number = rand::rng().random_range(1..=100);

    loop {
        println!("");
        println!("Please input your guess: ");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input!");
                continue;
            }
        };

        match guess.cmp(&number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too large!"),
            Ordering::Equal => {
                println!("Correct! You win!");
                break;
            }
        }
    }
}

fn main() {
    println!("Welcome to rust-cruncher, a set of small tools written in rust!");

    loop {
        let choice = main_menu_input();

        if choice == 1 {
            guessing_game();
        }
        if choice == 7 {
            return;
        }
    }
}
