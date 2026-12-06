/*
    Assignment: Project: final.rs
    Authors: Juan Durazo, Diego Gamez
    Course: CSc 372
    Instructor: L. McCann
    TAs: Claire, Hansen, and Bilal

    Description: Flashcard quiz taker. Study flashcards and definitions and 
                 quiz your knowledge. Add definitions directly to csv file. 

                 Loop and prompt player.
    
    Language: Rust
    Ex. Packages: std::io, std::fs, std::process
    Deficiencies: None
*/
use std::io;

use std::process;




fn create_file() {
    // handle checks for user's choice of file name.

}

fn _load_file() {

}


fn main() {
    
    println!("Welcome to the Flashcard Quiz Taker!\n\nEnter \"n\" to create a new flashcard set or \"m\" to modify an existing one (use \"help\" for commands):");
    // first prompt, ask user if they have a file or if a new file should be created.
    let mut user_input = String::new();

    // loop and ask until user chooses valid option
    loop {
        io::stdin().read_line(&mut user_input).expect("error");
        let user_choice = user_input.trim();
        // println!("user said: {user_choice}");

        // if not n, m, or exit, 
        if matches!(user_choice, "n" | "m" | "exit" | "help") {
            if user_choice == "exit" {
                process::exit(0);
            } else if user_choice == "help" {
                println!("n: create new flashcard set.\nm: use or modify existing flashcard set.\nexit: terminate program.")
            }
            break;
        }

        println!("invalid option, please enter \"n\" to create a new flashcard set or \"m\" to use an existing one:");
        user_input.clear();
    }

    // switch case

}
