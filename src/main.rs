use std::io;

fn main_menu() {
    // introduce auto numbering for array components later
    let menu_options: [&str; 5] = [
        "1. Number guessing game",
        "2. Current date and time",
        "3. Time since you were born",
        "4. Dice rolling simulator",
        "5. Coin flipping simulator",
    ];

    for option in menu_options {
        println!("{}", option);
    }
}

fn main_menu_input() {
    println!("");

    println!("Enter menu selection number: ");

    let mut menu_selection = String::new();

    io::stdin()
        .read_line(&mut menu_selection)
        .expect("Failed to reach line");

    println!("Your selection was: {menu_selection}");
}

fn main() {
    println!("Welcome to rust-cruncher, a set of small tools written in rust!");

    main_menu();

    main_menu_input();
}
