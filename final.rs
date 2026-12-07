/*
    Assignment: Project: final.rs
    Authors: Juan Durazo, Diego Gamez
    Course: CSc 372
    Instructor: L. McCann
    TAs: Claire, Hansen, and Bilal

    Description: This program is a terminal Flashcard quiz taker. You can study
                 flashcards and definitions or quiz your knowledge on them. The
                 program focuses on loops, IO, and reading/writing to files. The 
                 user is prompted to either load an existing file or create a
                 new one. Once chosen, the program loops through, prompting the
                 user. They have a list of commands to let them interact with
                 their flashcards. The user can add/delete flashcards, quiz 
                 themselves, print all flashcards, or find a word's definition.
                 This is all done with a csv file, where the first item in each
                 line is the word, and the second is the definition. Main has 
                 two main loops: the one that handles the file choosing, and 
                 the other one that handles the file modifying with a switch
                 case. The user is able to terminate the program any time by
                 typing "exit" to the terminal.

    
    Language: Rust
    Ex. Packages: std::io, std::fs::File, std::fs, std::io::Write, std::process
                  std::path::Path, rand::prelude::*
    Deficiencies: None
*/

use std::io;
use std::fs::File;
use std::fs;
use std::io::Write;
use std::process;
use std::path::Path;
use rand::prelude::*;

/*
    This function creates a csv file with the specified filename given by the user.
    The file is stored in the same folder as the final.rs file.
*/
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
            process::exit(0);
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

    // returns the file name as a string
    file_name
}

/*
    This function loads a file by the given filename. It searches for the file in the current directory.
*/
fn load_file() -> String {
    println!("Enter your csv file's name: ('filename'.csv)");
    let mut user_input = String::new();
    let mut user_choice = String::new();
    // loop until valid file is chosen
    loop {
        user_input.clear();
        io::stdin().read_line(&mut user_input).expect("error");
        user_choice = user_input.trim().to_string();
        if &user_choice == "exit" {
            process::exit(0);
        }
        let path : &Path = Path::new(&user_choice);
        // check if exists and csv file extension
        if path.is_file() && path.extension().and_then(|ext| ext.to_str()).map(|ext| ext.eq_ignore_ascii_case("csv")).unwrap_or(false) {
            break;
        }

        println!("Invalid file name. Enter a .csv file:")
    }

    println!("user's file is: {user_choice}");
    user_choice
}

/*
    This file allows the user to modify an existing .csv file.
    The user can either add or delete entries. If adding, this function
    asks for the word of entry, and then asks for the definition of the word.
    If deleting an entry, the function asks for the word of entry, then searches
    for the entry and either deletes the first entry that matches or returns if
    the corresponding entry is not found.
    
*/
 fn modify_file<P>(filename: P) -> io::Result<()>
 where
    P: AsRef<Path>,
{
    // vector of all lines of file contents
    let content = fs::read_to_string(&filename)?;
    let mut lines: Vec<String> = content.lines().map(String::from).collect();
    
    let flashcard_amount = lines.len();
    loop {
        let mut user_input = String::new();
        let mut user_processed = String::new();
        println!("Enter modification command: \"add\" to add new entry, \"del\" to delete an entry, \"all\" to see all flashcards, or \"stop\" to exit file modification");
        user_input.clear();
        io::stdin().read_line(&mut user_input).expect("error");
        user_processed = user_input.trim().to_string();
        //if user enters command
        while !user_processed.is_empty() {
            //exit
            if user_processed.as_str() == "exit" {
                process::exit(0);
            //stop -> leave modify
            } else if user_processed.as_str() == "stop" {
                println!("Exiting Modify...");
                return Ok(());
            //add
            } else if user_processed.as_str() == "add" {
                println!("Enter word:");
                let mut word = String::new();
                io::stdin().read_line(&mut word).expect("error");
                let word = word.trim().to_string();
                println!("Enter definition:");
                let mut def = String::new();
                io::stdin().read_line(&mut def).expect("error");
                let def = def.trim().to_string();
                //check for empty word/definition
                if word.is_empty() || def.is_empty() {
                    println!("Enter a nonempty word and definition");
                    continue;
                }
                //add to file
                let mut file = match fs::OpenOptions::new().append(true).open(&filename) {
                    Ok(file) => file,
                    Err(error) => {
                        println!("Error while opening file");
                        return Ok(());
                    }
                };
                if let Err(error) = write!(file, "\n{word},{def}"){
                    println!("Error while writing to file");
                    return Ok(()); 
                }
                println!("New entry successfully added");
                break;
            //delete
            } else if user_processed.as_str() == "del" {
                if lines.len() == 0 {
                    println!("Flashcard set has no flashcards, add flashcards and try again.\nEnter your command:");
                    return Ok(());
                }
                println!("Enter word of entry you wish to delete:");
                let mut word = String::new();
                io::stdin().read_line(&mut word).expect("error");
                let word = word.trim().to_string();
                //check for empty word
                if word.is_empty() {
                    println!("Enter a nonempty word.");
                    continue;
                }
                //read file to find first occurrence of word
                let contents = match fs::read_to_string(&filename) {
                    Ok(text) => text,
                    Err(error) => {
                        println!("Error when reading file");
                        continue;
                    }
                };
                //delete entry
                //create a string to hold the updated file to then replace the old file
                let mut updated_file = String::new();
                //boolean to make sure something was deleted
                let mut deleted = false;
                //loop to find word entry
                for line in contents.split_inclusive('\n') {
                    //check we haven't deleted anything
                    if !deleted {
                        if let Some((name, definition)) = line.trim_end().split_once(',') {
                            if name.trim() == word {
                                deleted = true;
                                //skip this line
                                continue;
                            }
                        }
                    }
                    updated_file.push_str(line);
                }
                //check that we deleted something
                if !deleted {
                    println!("{word} was not found.");
                    continue;
                }
                //replace old file with new file
                match fs::write(&filename, updated_file) {
                    Ok(()) => println!("Deleted {word}."),
                    Err(error) => println!("Unable to update file"),
                }
                break;
            //all -> print all entries
            } else if user_processed.as_str() == "all" {
                all(&filename);
                break;
            //unknown command
            } else {
                println!("Could not verify command, try again");
                break;
            }
        }
    }
    Ok(())
 }

/*
    This function allows the user to test themselves by showing entries
    in random order, showing the definition and asking for the corresponding
    word for that entry. The user has unlimited attempts to guess, or can
    simply skip the entry. After all entries have been shown, the user recieves a
    score, where points are only awarded for first-time correct answers.
*/
fn quiz<P>(filename: P) -> io::Result<()> 
where
    P: AsRef<Path>,
{
    
    // vector of all lines of file contents
    let content = fs::read_to_string(filename)?;
    let mut lines: Vec<String> = content.lines().map(String::from).collect();
    
    // base case
    if lines.len() == 0 {
        println!("Flashcard set has no flashcards, add flashcards and try again.\nEnter your command:");
        return Ok(());
    }
    let flashcard_amount = lines.len();

    // choose random number from vector range
    let mut rng = rand::rng();
    let mut counter = 0;
    // loop and choose random flashcard.
    while lines.len() != 0 {
        let random_index = rng.random_range(0..=(lines.len()-1));
        let chosen_flashcard = lines.remove(random_index);

        // let user guess
        let mut user_input = String::new();
        let mut user_guess = String::new();
        let flashcard: Vec<&str> = chosen_flashcard.split(",").collect();
        let answer = &flashcard[0];
        let definition = &flashcard[1];
        let mut correct = true;
        
        // loop until player guesses correctly or chooses next definition
        loop {
            println!("Definition: {definition}\n\nEnter answer (or enter \"next\" for next definition, \"exit\" to exit program):");
            user_input.clear();
            io::stdin().read_line(&mut user_input).expect("error");
            user_guess = user_input.trim().to_string();

            if user_guess.as_str() == *answer {
                println!("Correct!\n");
                if correct == true {
                    counter += 1;
                }
                break;
            } else if user_guess.as_str() == "exit" {
                process::exit(0);
            } else if user_guess.as_str() == "next" {
                println!("Answer: {answer}\n");
                break;
            }

            println!("incorrect guess, Try again (or enter \"next\" to move on).");
            correct = false;
        }
    }
    let mut percentage = (counter as f64 / flashcard_amount as f64) * 100 as f64;
    if percentage.fract() == 0.0 {
        println!("\nStudied all definitions! Score: {}/{} ({}%)", counter, flashcard_amount, percentage);
    } else {
        println!("\nStudied all definitions! Score: {}/{} ({:.2}%)", counter, flashcard_amount, percentage);
    }
    
    Ok(())
}

/*
    This function prints out all the flashcard entries in the file. It loops 
    through each line in the csv file and prints it out in the terminal with
    the word and then the definition. If there are no flashcards, it notifies
    the user.
*/
fn all<P>(filename: P) -> io::Result<()> 
where
    P: AsRef<Path>,
{
    // vector of all lines of file contents
    let content = fs::read_to_string(filename)?;
    let mut lines: Vec<String> = content.lines().map(String::from).collect();
    
    // base case
    if lines.len() == 0 {
        println!("Flashcard set has no flashcards, add flashcards and try again.\nEnter your command:");
        return Ok(());
    }

    // iterate and print all
    for i in 0..lines.len()  {
        let flashcard_parts: Vec<&str> = lines[i].split(",").collect();
        let answer = &flashcard_parts[0];
        let definition = &flashcard_parts[1];
        println!("{}: {}\n", answer, definition);
    }
    println!("Enter your command:");
    Ok(())
}

/*
    This function finds a given word and prints out its definition. It takes
    the user's input and loops through the file until it finds the word. If
    the word is not found, the user is notified. If it is, the defintion is
    printed.
*/
fn find<P>(filename: P) -> io::Result<()>
where
    P: AsRef<Path>,
{
    // vector of all lines of file contents
    let content = fs::read_to_string(filename)?;
    let mut lines: Vec<String> = content.lines().map(String::from).collect();
    
    // base case
    if lines.len() == 0 {
        println!("Flashcard set has no flashcards, add flashcards and try again.\nEnter your command:");
        return Ok(());
    }

    println!("Enter a word to search for its definition (or \"stop\" to quit search or \"exit\" to exit program): ");

    // let user enter a word to search
    let mut user_input = String::new();
    let mut user_word = String::new();
    
    loop {
        user_input.clear();
        io::stdin().read_line(&mut user_input).expect("error");
        user_word = user_input.trim().to_string().to_lowercase();

        if user_word.as_str() == "exit" {
            process::exit(0);
        }
        if user_word.as_str() == "stop" {
            println!("Enter your next command:");
            return Ok(());
        }

        // loop and find definition
        for flashcard in &lines {
            let flashcard_parts: Vec<&str> = flashcard.split(",").collect();
            let answer = &flashcard_parts[0];
            let definition = &flashcard_parts[1];
            if user_word.as_str() == *answer {
                println!("{definition}");
                return Ok(());
            }
        }

        println!("Word not found, try again (or \"stop\" to quit search or \"exit\" to exit program):");

    }

    Ok(())
}


fn main() {
    
    println!("Welcome to the Flashcard Quiz Taker!\n\nEnter \"n\" to create a new flashcard set, \"l\" to load an existing one (use \"help\" for commands):");
    // first prompt, ask user if they have a file or if a new file should be created.
    let mut user_input = String::new();
    let mut user_choice = String::new();
    // loop and ask until user chooses valid command
    loop {
        user_input.clear();
        io::stdin().read_line(&mut user_input).expect("error");
        user_choice = user_input.trim().to_string();

        // if not n, l, or exit, loop again.
        if matches!(user_choice.as_str(), "n" | "l" | "exit" | "help") {
            if user_choice == "exit" {
                process::exit(0);
            } else if user_choice == "help" {
                println!("Command List:\nn: create new flashcard set.\nm: use or modify existing flashcard set.\nhelp: prints command list.\nexit: terminate program.\n\nEnter your command:");
                continue;
            }
            break;
        }

        println!("invalid command, please enter \"n\" to create a new flashcard set or \"l\" to use an existing one: (use \"help\" for commands):");
    }

    // get file 
    let mut file_name = String::new();
    if user_choice == "n" {
        file_name = create_file();
        println!("File created successfully!\n");
    } else {
        file_name = load_file();
        println!("File loaded successfully\n");
    }

    println!("Command List:\nm: add or delete from flashcard set.\nq: quiz yourself.\na: print all words and their definitions.\nf: find a specific definition based on the word.\nhelp: prints command list.\nexit: terminate program.\n\nEnter your command:");
    

    // loop and prompt user for command.
    let mut user_input = String::new();
    let mut user_choice = String::new();
    loop {
        user_input.clear();
        io::stdin().read_line(&mut user_input).expect("error");
        user_choice = user_input.trim().to_string();

        // switch case, all possible commands the user can enter
        // If the command is not in the switch case, the catch all case
        // notifies the user.
        match user_choice.as_str() {
            "exit" => process::exit(0),
            "help" => println!("Command List:\nm: add or delete from flashcard set.\nq: quiz yourself.\na: print all words and their definitions.\nf: find a specific definition based on the word.\nhelp: prints command list.\nexit: terminate program.\n\nEnter your command:"),
            "m" => modify_file(&file_name).expect("REASON"),
            "q" => quiz(&file_name).expect("REASON"),
            "a" => all(&file_name).expect("REASON"),
            "f" => find(&file_name).expect("REASON"),
            _ => println!("Inavlid command. Try again or type \"help\" for a list of commands.\n\nEnter your command:"),
        }
    }

}