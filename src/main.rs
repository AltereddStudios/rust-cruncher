use clearscreen;
use rand::prelude::*;
use std::{
    cmp::Ordering,
    io::{self, Write},
    thread::sleep,
    time::Duration,
};

const SLEEP_DEFAULT: u64 = 1500; // default sleep time to use across apps
const SPEED_DEFAULT: u64 = 40; // default typing animation speed

// Typing animation (with a newline)
fn type_text_nl(message: &str, delay: u64) {
    for letter in message.chars() {
        print!("{}", letter);
        io::stdout().flush().unwrap();
        sleep(Duration::from_millis(delay));
    }
    println!();
}

// Typing animation without a newline
fn type_text(message: &str, delay: u64) {
    for letter in message.chars() {
        print!("{}", letter);
        io::stdout().flush().unwrap();
        sleep(Duration::from_millis(delay));
    }
}

fn main_menu(delay: u64) {
    // introduce auto numbering for array components later
    let menu_options: [&str; 8] = [
        "1. Number guessing game",
        "2. Current date and time",
        "3. Time since you were born",
        "4. Dice rolling simulator",
        "5. Fibonacci number picker",
        "6. String reverser",
        "7. About",
        "8. Exit",
    ];

    for option in menu_options {
        type_text_nl(option, delay);
    }
}

fn main_menu_input() -> i32 {
    let mut speedup: f32 = 1.0;
    loop {
        main_menu((20.0 / speedup) as u64);
        sleep(Duration::from_millis(50));
        type_text("\nPlease select an option: ", SPEED_DEFAULT);

        let mut menu_selection = String::new();

        io::stdin()
            .read_line(&mut menu_selection)
            .expect("Failed to read line");

        match menu_selection.trim().parse() {
            Ok(num) => return num,
            Err(_) => {
                clearscreen::clear().expect("Failed to clear screen");
                type_text_nl("Invalid input!\n", SPEED_DEFAULT);
                speedup += 0.5;
            }
        };
    }
}

fn guessing_game() {
    type_text_nl("\nThis is the number guessing game!", SPEED_DEFAULT);
    type_text_nl(
        "Your goal is to correctly guess the number between 1 and 100!\n",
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
                type_text_nl("Invalid input!", SPEED_DEFAULT);
                continue;
            }
        };

        match guess.cmp(&number) {
            Ordering::Less => type_text_nl("Too small!\n", SPEED_DEFAULT),
            Ordering::Greater => type_text_nl("Too large!\n", SPEED_DEFAULT),
            Ordering::Equal => {
                type_text("\nCorrect! ", SPEED_DEFAULT + 20);
                sleep(Duration::from_millis(SLEEP_DEFAULT / 2));
                type_text_nl("You win!", SPEED_DEFAULT + 20);
                sleep(Duration::from_millis(SLEEP_DEFAULT));
                println!();
                break;
            }
        }
    }
}

fn current_time() {}

fn about_game() {}

fn main() {
    type_text_nl(
        "Welcome to rust-cruncher, a set of small tools written in rust!",
        SPEED_DEFAULT,
    );
    sleep(Duration::from_millis(SLEEP_DEFAULT));
    println!();

    loop {
        let choice = main_menu_input();

        match choice {
            1 => {
                clearscreen::clear().expect("Failed to clear screen");
                guessing_game();
            }
            2 => {
                clearscreen::clear().expect("Failed to clear screen");
                current_time();
            }
            7 => {
                clearscreen::clear().expect("Failed to clear screen");
                about_game();
            }
            8 => {
                println!();
                type_text_nl("Exiting...", SPEED_DEFAULT);
                return;
            }
            _ => {
                clearscreen::clear().expect("Failed to clear screen");
                type_text_nl("Invalid input!\n", SPEED_DEFAULT);
            }
        }
    }
}
