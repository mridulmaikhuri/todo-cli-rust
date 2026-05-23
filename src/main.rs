use std::io;

fn main() {
    loop {
        let mut command = String::from("");
        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");

        let words: Vec<String> = command
            .split_whitespace()
            .map(|x| x.to_lowercase())
            .collect();
        
        if words.is_empty() {
            println!("No command entered.\nPlease enter a command.");
        } else if (words[0] == "exit") || (words[0] == "quit") {
            println!("Exiting the program...");
            break;
        } else if words[0] == "todo" {
            // Write the logic to process add command, rem command, upd command and help command.
            continue;
        } else {
            println!("Invalid command entered!");
        }
    }
}
