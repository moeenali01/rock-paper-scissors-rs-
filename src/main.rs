use std::io;
use rand::Rng;

fn main() {
    println!("Welcome to the Rock-Paper-Scissors game!");
    println!("Enter your choice (rock, paper, or scissors):");

    loop{
        println!("Enter your choice (rock, paper, or scissors- type 'exit' to quit):");
        let player_choice = user_input();
        if player_choice == "exit" {
            println!("Goodbye!");
            break;
        }

        let computer_choice = get_computer_choice();

        println!("You chose: {}", player_choice);
        println!("The computer chose: {}", computer_choice);
        
        let result = determine_result(player_choice, computer_choice);
        println!("{}", result);
    }

}

fn user_input() -> String {
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        let input = input.trim().to_lowercase();
        if input == "rock" || input == "paper" || input == "scissors" || input == "exit" {
            return input;
        } else {
            println!("Invalid input. Please enter rock, paper, or scissors.");
        }
    }
}

fn get_computer_choice() -> String {
    let choices = ["rock", "paper", "scissors"];
    let random_index = rand::thread_rng().gen_range(0..choices.len());
    choices[random_index].to_string()
}

fn determine_result(player_choice: String, computer_choice: String) -> String {
    if player_choice == computer_choice {
        "It's a tie!".to_string()
    } else if (player_choice == "rock" && computer_choice == "scissors")
        || (player_choice == "paper" && computer_choice == "rock")
        || (player_choice == "scissors" && computer_choice == "paper")
    {
        "You win!".to_string()
    } else {
        "You lose!".to_string()
    }
}
