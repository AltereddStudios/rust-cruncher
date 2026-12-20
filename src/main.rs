use clearscreen;
use rand::prelude::*;
use std::{
    cmp::Ordering,
    io::{self, Write},
    thread::sleep,
    time::Duration,
};

const SLEEP_DEFAULT: u64 = 1500; // default sleep time to use across apps
const SPEED_DEFAULT: u64 = 50; // default typing animation speed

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
        type_text(option, delay);
    }
}

fn main_menu_input() -> i32 {
    let mut speedup: f32 = 1.0;
    loop {
        main_menu((25.0 / speedup) as u64);
        sleep(Duration::from_millis(50));
        type_text("\nPlease select an option: ", SPEED_DEFAULT);

        let mut menu_selection = String::new();

        io::stdin()
            .read_line(&mut menu_selection)
            .expect("Failed to reach line");

        match menu_selection.trim().parse() {
            Ok(num) => return num,
            Err(_) => {
                clearscreen::clear().expect("Failed to clear screen");
                type_text("Invalid input!\n", SPEED_DEFAULT);
                speedup += 1.5;
            }
        };
    }
}

fn guessing_game() {
    type_text("\nThis is the number guessing game!", SPEED_DEFAULT);
    type_text(
        "\nYour goal is to correctly guess the number between 1 and 100!",
        SPEED_DEFAULT,
    );

    let number = rand::rng().random_range(1..=100);

    loop {
        type_text("Please input your guess: ", SPEED_DEFAULT);

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                type_text("Invalid input!", SPEED_DEFAULT);
                continue;
            }
        };

        match guess.cmp(&number) {
            Ordering::Less => type_text("Too small!\n", SPEED_DEFAULT),
            Ordering::Greater => type_text("Too large!\n", SPEED_DEFAULT),
            Ordering::Equal => {
                type_text("\nCorrect! You win!\n", 70);
                sleep(Duration::from_millis(SLEEP_DEFAULT));
                break;
            }
        }
    }
}

fn current_time() {}

fn main() {
    type_text(
        "Welcome to rust-cruncher, a set of small tools written in rust!",
        SPEED_DEFAULT,
    );
    sleep(Duration::from_millis(1500));
    println!();

    loop {
        let choice = main_menu_input();

        match choice {
            1 => {
                clearscreen::clear().expect("Failed to clear screen");
                guessing_game();
            }
            7 => {
                println!();
                type_text("Exiting...", SPEED_DEFAULT);
                return;
            }
            _ => {
                clearscreen::clear().expect("Failed to clear screen");
                type_text("Invalid input!\n", SPEED_DEFAULT);
            }
        }
    }
}
