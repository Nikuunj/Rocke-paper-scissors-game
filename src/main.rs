use rand::RngExt;
use std::io::*;

fn main() {
    let mut rng = rand::rng();
    let mut your_score = 0;
    let mut comp_score = 0;
    println!("---- Play the Rock paper Scissors");
    println!("R - rock");
    println!("P - paper");
    println!("S - Scissors");
    println!("Q - Quit");

    loop {
        let mut guess: String = String::new();
        std::io::stdin()
            .read_line(&mut guess)
            .expect("---- Fail to read line");

        let mut guess = guess.trim().to_uppercase();

        if guess == "Q" {
            println!("Game exited.");
            break;
        }

        if guess != "R" && guess != "P" && guess != "S" {
            println!("Invalid input! Use R, P, S or Q.");
            continue;
        }

        let comp = rng.random_range(0..=2);

        let comp_choice = match comp {
            0 => "R",
            1 => "P",
            _ => "S",
        };

        match (guess.as_str(), comp_choice) {
            ("R", "S") | ("P", "R") | ("S", "P") => {
                your_score = your_score + 1;
                println!("You win!")
            }
            ("R", "P") | ("P", "S") | ("S", "R") => {
                comp_score = comp_score + 1;
                println!("Computer wins!")
            }
            _ => println!("It's a draw!"),
        }

        guess.clear();

        println!("Press Q to quit or any other key to continue...");

        std::io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read");

        if guess.trim().to_uppercase() == "Q" {
            println!("Game exited...");
            break;
        }

        println!("Restarted Game...")
    }

    println!("Your score - {}", your_score);
    println!("Computer Score - {}", comp_score);
    println!("Total number of Game - {}", your_score + comp_score);
}

