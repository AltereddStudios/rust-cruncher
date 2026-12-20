use clearscreen;
use rand::prelude::*;
use std::{
    cmp::Ordering,
    io::{self, Write},
    thread::sleep,
    time::Duration,
};

const DEFAULT_SLEEP: u64 = 1500; // default sleep time to use across apps

// Typing animation
fn type_text(message: &str, delay: u64) {
    for letter in message.chars() {
        print!("{}", letter);
        io::stdout().flush().unwrap();
        sleep(Duration::from_millis(delay));
    }
    println!();
}

fn main_menu(delay: u64) {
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
        for letter in option.chars() {
            print!("{}", letter);
            io::stdout().flush().unwrap();
            sleep(Duration::from_millis(delay));
        }
        println!();
    }
}

fn main_menu_input() -> i32 {
    let mut speedup: f32 = 1.0;
    loop {
        main_menu((25.0 / speedup) as u64);
        sleep(Duration::from_millis(50));
        type_text("\nPlease select an option: ", 50);

        let mut menu_selection = String::new();

        io::stdin()
            .read_line(&mut menu_selection)
            .expect("Failed to reach line");

        match menu_selection.trim().parse() {
            Ok(num) => return num,
            Err(_) => {
                clearscreen::clear().expect("Failed to clear screen");
                println!("Invalid input!\n");
                speedup += 1.5;
            }
        };
    }
}

fn guessing_game() {
    type_text("\nThis is the number guessing game!", 40);
    type_text(
        "\nYour goal is to correctly guess the number between 1 and 100!",
        50,
    );

    let number = rand::rng().random_range(1..=100);

    loop {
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
            Ordering::Less => println!("Too small!\n"),
            Ordering::Greater => println!("Too large!\n"),
            Ordering::Equal => {
                type_text("\nCorrect! You win!\n", 70);
                sleep(Duration::from_millis(DEFAULT_SLEEP));
                break;
            }
        }
    }
}

fn main() {
    type_text(
        "Welcome to rust-cruncher, a set of small tools written in rust!",
        50,
    );
    sleep(Duration::from_millis(1500));
    println!();

    loop {
        let choice = main_menu_input();

        if choice == 1 {
            clearscreen::clear().expect("Failed to clear screen");
            guessing_game();
        }
        if choice == 7 {
            println!();
            type_text("Exiting...", 90);
            return;
        }
        if choice > 7 || choice <= 0 {
            // ENSURE TO UPDATE ACCORDING TO AMOUNT OF APPS
            clearscreen::clear().expect("Failed to clear screen");
            println!("Invalid input!\n");
        }
    }
}
