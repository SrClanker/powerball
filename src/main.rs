use rand::Rng;
use std::collections::HashSet;
use std::io;

const MAX_WHITEBALL_NUMBERS: usize = 5;
const MAX_WHITEBALL_RANGE: u32 = 69;
const MAX_POWERBALL_RANGE: u32 = 26;
const MINIMUM_CORRECT_NUMBERS: u32 = 4; // Minimum to get right before simulation ends.

fn main() {
    let mut chosen_whiteball_numbers = HashSet::new();
    while chosen_whiteball_numbers.len() < MAX_WHITEBALL_NUMBERS {
        println!("\nGuess a whiteball number");
        println!("--------------------------");

        let number = get_number();

        if number > MAX_WHITEBALL_RANGE {
            println!(
                "Number must not be greater than {} ...",
                MAX_WHITEBALL_RANGE
            );
            continue;
        }

        if chosen_whiteball_numbers.contains(&number) {
            println!("No duplicate numbers allowed ...");
        }

        chosen_whiteball_numbers.insert(number);
    }

    let chosen_powerball_number = loop {
        println!("\nGuess a powerball number");
        println!("--------------------------");

        let number = get_number();

        if number > MAX_POWERBALL_RANGE {
            println!(
                "Number must not be greater than {} ...",
                MAX_POWERBALL_RANGE
            );
            continue;
        }

        break number;
    };

    let mut times_ran = 0;
    let mut correct_numbers = 0;

    while correct_numbers < MINIMUM_CORRECT_NUMBERS {
        let powerball_number = rand::rng().random_range(1..=MAX_POWERBALL_RANGE);
        correct_numbers = 0;

        let mut whiteball_numbers = HashSet::new();
        while whiteball_numbers.len() < MAX_WHITEBALL_NUMBERS {
            let number = rand::rng().random_range(1..=MAX_WHITEBALL_RANGE);
            whiteball_numbers.insert(number);
        }

        for generated_number in &whiteball_numbers {
            if chosen_whiteball_numbers.contains(generated_number) {
                correct_numbers += 1
            }
        }

        times_ran += 1;

        println!(
            "\nWhiteball numbers: {:?}, Powerball: {}",
            whiteball_numbers, powerball_number
        );
        println!(
            "Chosen whiteball numbers: {:?}, Chosen powerball: {}",
            chosen_whiteball_numbers, chosen_powerball_number
        );
        println!("Correct guesses: {}", correct_numbers);
        println!("Times simulation ran: {}", times_ran);

        if chosen_powerball_number == powerball_number {
            println!("You got the powerball!");
        }
    }
}

fn get_number() -> u32 {
    let number = loop {
        let mut number = String::new();

        io::stdin()
            .read_line(&mut number)
            .expect("Failed to read line ...");

        let _number: u32 = match number.trim().parse() {
            Ok(num) => break num,
            Err(_) => continue,
        };
    };

    number
}
