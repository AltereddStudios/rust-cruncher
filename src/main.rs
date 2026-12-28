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

fn format_number(number: i64) -> String {
    let number = number.to_string();
    let mut result = String::new();

    for (i, digit) in number.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(digit);
    }

    result.chars().rev().collect()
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

fn input_number(prompt: &str) -> i64 {
    loop {
        print!("{prompt}");
        io::stdout().flush().unwrap();

        let input = read_line();

        if let Ok(num) = input.trim().parse::<i64>() {
            return num;
        }
        println!();
        println!("Invalid input!\n");
    }
}

fn main_menu(delay: u64) {
    // introduce auto numbering for array components later
    let menu_options: [&str; 5] = [
        "1. Number guessing game",
        "2. Current date and time",
        "3. Time since you were born",
        "4. Dice rolling simulator (d6)",
        "5. Exit",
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
                println!("Invalid input!\n");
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

        let input = read_line();

        let input: u32 = match input.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input!");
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
        let input = input_number("Enter your year of birth: ");
        if input < 0 || input > 9999 {
            println!("Invalid year! Please enter a valid year!\n\n");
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
        let input = input_number("Enter your month of birth (using month numbers 1-12): ");
        if input <= 0 || input > 12 {
            println!("Invalid month! Please enter a valid month number! \n");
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
        let input = input_number("Enter your day of birth (number): ");
        if input <= 0 || input > max_days || !is_leap_year && month == 2 && input == 29 {
            println!("Invalid day! Please enter a valid date! \n");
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

    if birth_date > today {
        type_text_nl("Birth date cannot be in the future!\n", SPEED_DEFAULT / 2);
        return;
    }

    let days_alive = today.signed_duration_since(birth_date).num_days();
    let hours_alive = days_alive * 24;
    let mins_alive = hours_alive * 60;
    let secs_alive = mins_alive * 60;

    type_text_nl("Time since birth:", SPEED_DEFAULT);

    type_text_nl(
        &format!("{:<10} {}", "Days:", format_number(days_alive)),
        SPEED_DEFAULT,
    );
    type_text_nl(
        &format!("{:<10} {}", "Hours:", format_number(hours_alive)),
        SPEED_DEFAULT,
    );
    type_text_nl(
        &format!("{:<10} {}", "Minutes:", format_number(mins_alive)),
        SPEED_DEFAULT,
    );
    type_text_nl(
        &format!("{:<10} {}", "Seconds:", format_number(secs_alive)),
        SPEED_DEFAULT,
    );
    sleep(Duration::from_millis(SLEEP_DEFAULT * 2));
    println!();
}

fn dice_simulator() {
    type_text_nl("This is the dice rolling simulator", SPEED_DEFAULT / 2);
    type_text_nl(
        "With it, you are able to roll x amount of d6 die, and see statistics!\n",
        SPEED_DEFAULT / 2,
    );

    let dice_count = loop {
        let input = input_number("How many die would you like to roll: ");

        if input > 0 {
            break input;
        }

        println!("Please enter a valid positive integer!");
    };

    let mut freq = [0u64; 6];
    let mut total: u64 = 0;

    type_text_nl(&format!("\nRolling {dice_count} d6 dice..."), SPEED_DEFAULT);

    // rolling die and adding to total
    let mut rng = rand::rng();

    for _ in 0..dice_count {
        let roll = rng.random_range(1..=6);

        freq[(roll - 1) as usize] += 1;
        total += roll;
    }

    // mean calc
    let mean = total as f64 / dice_count as f64;

    // mode calc
    let highest_freq = *freq.iter().max().unwrap();

    println!("\nResults");

    for (index, &freq) in freq.iter().enumerate() {
        let percentage = freq as f64 / dice_count as f64 * 100.0;

        println!("{}: {:>6} ({:.2}%)", index + 1, freq, percentage);
    }

    println!("\nMean: {:.4}", mean);
    print!("Mode: ");

    for (index, &frequency) in freq.iter().enumerate() {
        if frequency == highest_freq {
            print!("{} ", index + 1);
        }
    }

    println!("\n");
    sleep(Duration::from_millis(SLEEP_DEFAULT * 2));
}

fn main() {
    type_text_nl(
        "Welcome to rust-cruncher, a set of small tools written in rust!",
        SPEED_DEFAULT,
    );
    sleep(Duration::from_millis(SLEEP_DEFAULT / 3));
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
            4 => {
                clear_screen();
                dice_simulator();
            }
            5 => {
                type_text_nl("\nExiting...", SPEED_DEFAULT);
                return;
            }
            _ => {
                clear_screen();
                println!("Invalid input!\n");
            }
        }

        game_loops += 1;
    }
}
