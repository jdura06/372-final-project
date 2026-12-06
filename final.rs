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
    Ex. Packages: std::io, std::fs::File, 
    Deficiencies: None
*/
use std::io;
use std::fs::File;
use std::fs;
use std::io::Write;
use std::process;
use std::path::Path;

fn create_file() -> String {
    // ask for file name and handle checks for user's choice of file name.
    println!("Name your file:");
    let mut user_input = String::new();
    let mut user_choice = String::new();
    // loop until valid name is chosen; no punctuation allowed.
    loop {
        user_input.clear();
        io::stdin().read_line(&mut user_input).expect("error");
        user_choice = user_input.trim().to_string();
        if &user_choice == "exit" {
            process::exit(1);
        }

        // check if punctuation is used
        if !user_choice.to_string().chars().any(|c| c.is_ascii_punctuation()) && !user_choice.contains(' '){
            break;
        }

        println!("Invalid name. Make sure the file name contains no punctuation or spaces. Try again:");
        
    }
    println!("User's file name = {user_choice}");

    // create file
    let file_name = format!("{user_choice}.csv");
    println!("User's file will be {file_name}");

    if let Err(e) = fs::write(&file_name, "") {
        eprintln!("Error: {}", e);
    }

    file_name
}

fn load_file() -> String {
    println!("Enter your csv file's name:");
    let mut user_input = String::new();
    let mut user_choice = String::new();
    // loop until valid file is chosen
    loop {
        user_input.clear();
        io::stdin().read_line(&mut user_input).expect("error");
        user_choice = user_input.trim().to_string();
        if &user_choice == "exit" {
            process::exit(1);
        }
        let path : &Path = Path::new(&user_choice);
        // check if exists and csv file extension
        if Path::new(&user_choice).is_file() && path.extension().and_then(|ext| ext.to_str()).map(|ext| ext.eq_ignore_ascii_case("csv")).unwrap_or(false) {
            break;
        }

        println!("Invalid file name. Enter a .csv file:")
    }

    println!("user's file is: {user_choice}");
    user_choice
}


fn main() {
    
    println!("Welcome to the Flashcard Quiz Taker!\n\nEnter \"n\" to create a new flashcard set or \"m\" to modify an existing one (use \"help\" for commands):");
    // first prompt, ask user if they have a file or if a new file should be created.
    let mut user_input = String::new();

    let mut user_choice = String::new();
    // loop and ask until user chooses valid command
    loop {
        user_input.clear();
        io::stdin().read_line(&mut user_input).expect("error");
        user_choice = user_input.trim().to_string();
        // println!("user said: {user_choice}");

        // if not n, m, or exit, loop again.
        if matches!(user_choice.as_str(), "n" | "m" | "exit" | "help") {
            if user_choice == "exit" {
                process::exit(0);
            } else if user_choice == "help" {
                println!("Command List:\nn: create new flashcard set.\nm: use or modify existing flashcard set.\nexit: terminate program.\n\nEnter your command:");
                continue;
            }
            break;
        }

        println!("invalid command, please enter \"n\" to create a new flashcard set or \"m\" to use an existing one: (use \"help\" for commands):");
    }

    // get file 
    let mut file_name = String::new();
    if user_choice == "n" {
        println!("user chose to create new file.");
        file_name = create_file();
    } else {
        println!("user chose to modify file.");
        file_name = load_file();
    }

    // switch case; make the file variable and prompt user with options to modify it, quiz, clear, etc...


}
