use chrono::{Local, NaiveDate};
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

fn input_number(prompt: &str, speed: u64) -> i64 {
    loop {
        type_text(prompt, speed);
        let input = read_line();

        if let Ok(num) = input.trim().parse::<i64>() {
            return num;
        }
        println!();
        type_text("Invalid input!", speed);
    }
}

fn main_menu(delay: u64) {
    // introduce auto numbering for array components later
    let menu_options: [&str; 7] = [
        "1. Number guessing game",
        "2. Current date and time",
        "3. Time since you were born",
        "4. Dice rolling simulator",
        "5. Fibonacci number picker",
        "6. String reverser",
        "7. Exit",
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

fn time_since_birth() {
    let year = loop {
        let input = input_number("Enter your year of birth: ", SPEED_DEFAULT / 2);
        if input < 0 || input > 9999 {
            type_text_nl(
                "Invalid year! Please enter a valid year!\n\n",
                SPEED_DEFAULT / 2,
            );
        } else {
            break input;
        }
    };

    let is_leap_year = if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
        true
    } else {
        false
    };

    let month = loop {
        let input = input_number(
            "Enter your month of birth (using month numbers 1-12): ",
            SPEED_DEFAULT / 2,
        );
        if input <= 0 || input > 12 {
            type_text_nl(
                "Invalid month! Please enter a valid month number! \n",
                SPEED_DEFAULT / 2,
            );
        } else {
            break input;
        }
    };

    let max_days = match month {
        2 => 29,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };

    let day = loop {
        let input = input_number("Enter your day of birth (number): ", SPEED_DEFAULT / 2);
        if input <= 0 || input > max_days || !is_leap_year && month == 2 && input == 29 {
            type_text_nl(
                "Invalid day! Please enter a valid date! \n",
                SPEED_DEFAULT / 2,
            );
        } else {
            println!();
            break input;
        }
    };

    type_text_nl(
        &format!("Your date of birth is {day}/{month}/{year}\n"),
        SPEED_DEFAULT,
    );

    let birth_date =
        NaiveDate::from_ymd_opt(year as i32, month as u32, day as u32).expect("Invalid birth date");

    let today = Local::now().date_naive();

    let days_alive = today.signed_duration_since(birth_date).num_days();
    let hours_alive = days_alive * 24;
    let minutes_alive = hours_alive * 60;
    let seconds_alive = minutes_alive * 60;

    type_text_nl(
        &format!("Days since birth: {days_alive}"),
        SPEED_DEFAULT / 2,
    );
    type_text_nl(
        &format!("Hours since birth: {hours_alive}"),
        SPEED_DEFAULT / 2,
    );
    type_text_nl(
        &format!("Minutes since birth: {minutes_alive}"),
        SPEED_DEFAULT / 2,
    );
    type_text_nl(
        &format!("Seconds since birth: {seconds_alive}\n"),
        SPEED_DEFAULT / 2,
    );
    sleep(Duration::from_millis(SLEEP_DEFAULT));
}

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
                time_since_birth();
            }
            4..=6 => type_text_nl("coming soon!\n", SPEED_DEFAULT * 3),
            7 => {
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
