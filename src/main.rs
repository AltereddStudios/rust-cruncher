use chrono::Local;
use clearscreen::clear;
use rand::prelude::*;
use std::{
    cmp::Ordering,
    io::{self, Write},
    thread::sleep,
    time::Duration,
};

const SLEEP_DEFAULT: u64 = 1500; // default sleep time to use across apps
const SPEED_DEFAULT: u64 = 50; // defualt typing animation speed

// Typing animation without a newline
fn type_text(message: &str, delay: u64) {
    for letter in message.chars() {
        print!("{}", letter);
        io::stdout().flush().unwrap();
        sleep(Duration::from_millis(delay));
    }
}

// Typing animation (with a newline)
fn type_text_nl(message: &str, delay: u64) {
    type_text(message, delay);
    println!();
}

fn clear_screen() {
    clear().expect("Failed to clear screen");
}

fn read_line() -> String {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    input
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

fn main_menu_input(delay: u64) -> i32 {
    loop {
        main_menu(delay);
        sleep(Duration::from_millis(50));
        type_text("\nPlease select an option: ", SPEED_DEFAULT);

        let input = read_line();

        match input.trim().parse() {
            Ok(num) => return num,
            Err(_) => {
                clear_screen();
                type_text_nl("Invalid input!\n", SPEED_DEFAULT);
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
        type_text("Please input your guess: ", SPEED_DEFAULT / 2);

        let input = read_line();

        let input: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                type_text_nl("Invalid input!", SPEED_DEFAULT / 2);
                continue;
            }
        };

        match input.cmp(&number) {
            Ordering::Less => type_text_nl("Too small!\n", SPEED_DEFAULT),
            Ordering::Greater => type_text_nl("Too large!\n", SPEED_DEFAULT),
            Ordering::Equal => {
                type_text("\nCorrect! ", SPEED_DEFAULT + 20);
                sleep(Duration::from_millis(SLEEP_DEFAULT / 3));
                type_text_nl("You win!", SPEED_DEFAULT + 20);
                sleep(Duration::from_millis(SLEEP_DEFAULT));
                println!();
                break;
            }
        }
    }
}

fn current_time() {
    let now = Local::now();
    type_text_nl(
        &format!("Date: {}", now.format("%A, %d %B %Y")),
        SPEED_DEFAULT,
    );
    type_text_nl(
        &format!("Time: {}", now.format("%I:%M:%S %p")),
        SPEED_DEFAULT,
    );
    type_text_nl(
        &format!("Timezone: UTC{}", now.format("%:z")),
        SPEED_DEFAULT,
    );
    println!();
    sleep(Duration::from_millis(SLEEP_DEFAULT));
}

fn about_game() {}

fn main() {
    type_text_nl(
        "Welcome to rust-cruncher, a set of small tools written in rust!",
        SPEED_DEFAULT,
    );
    sleep(Duration::from_millis(SLEEP_DEFAULT / 2));
    println!();

    let mut game_loops: u32 = 0;

    loop {
        let delay = if game_loops == 0 { 20 } else { 13 };

        let choice = main_menu_input(delay);

        match choice {
            1 => {
                clear_screen();
                guessing_game();
            }
            2 => {
                clear_screen();
                current_time();
            }
            3 => {
                clear_screen();
                println!("coming soon!")
            }
            4..=6 => type_text_nl("coming soon!\n", SPEED_DEFAULT * 3),
            7 => {
                clear_screen();
                about_game();
            }
            8 => {
                type_text_nl("\nExiting...", SPEED_DEFAULT);
                return;
            }
            _ => {
                clear_screen();
                type_text_nl("Invalid input!\n", SPEED_DEFAULT);
            }
        }

        game_loops += 1;
    }
}
