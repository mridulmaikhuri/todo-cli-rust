use std::{io, fs};
use std::fs::File;
use std::path::Path;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]

struct Task {
    id: usize,
    task: String,
    date: String,
}

fn create_file(path: &str) -> (bool, String) {
    if !Path::new(path).exists() {
        match File::create(path) {
            Ok(_) => (true, "Success".to_string()),
            Err(e) => (false, e.to_string()),
        }
    } else {
        (true, "File already exists".to_string())
    }
}

fn tokenize(input: &str) -> Result<Vec<String>, String> {
    // TODO: further scope of improvement in tokenizer
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for c in input.chars() {
        match c {
            '"' => {
                in_quotes = !in_quotes;
                if !in_quotes {
                    tokens.push(current.clone());
                    current.clear();
                }
            }
            ' ' => {
                if in_quotes {
                    current.push(c);
                } else if !current.is_empty() {
                    tokens.push(current.clone());
                    current.clear();
                }
            }
            _ => {
                current.push(c);
            }
        }
    }

    if in_quotes {
        return Err("Missing closing quote".to_string());
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    Ok(tokens)
}

fn add_to_json(path: &str, task: &str, date: &str) -> (bool, String) {
    // read existing json
    let content = match fs::read_to_string(path) {
        Ok(data) => data,
        Err(_) => "[]".to_string(),
    };

    // json -> vec<task>
    let mut tasks: Vec<Task> = match serde_json::from_str(
        if content.trim().is_empty() {
            "[]"
        } else {
            &content
        }
    ) {
        Ok(data) => data,
        Err(e) => return (false, e.to_string()),
    };

    let next_id = tasks.last().map_or(1, |t| t.id + 1);

    // add new task
    tasks.push(Task {
        id: next_id,
        task: task.to_string(),
        date: date.to_string(),
    });

    // vec<task> -> json
    let updated_json = match serde_json::to_string_pretty(&tasks) {
        Ok(data) => data,
        Err(e) => return (false, e.to_string()),
    };

    // write back to file
    match fs::write(path, updated_json) {
        Ok(_) => (true, "Entry added successfully".to_string()),
        Err(e) => (false, e.to_string()),
    }
}

fn add_task(command: &str, path: &str) -> (bool, String) {
    // format: add task "comlete rust project" time "27-05-2026"
    // format: add time "27-05-2026" task "medidate"
    // date => DD-MM-YYYY

    let tokens = match tokenize(command) {
        Ok(t) => t,
        Err(e) => {
            return (false, e);
        }
    };

    let mut task: Option<String> = None;
    let mut time: Option<String> = None;
    let mut i = 0;

    while i < tokens.len() {
        match tokens[i].as_str() {
            "task" => {
                if i + 1 < tokens.len() {
                    task = Some(tokens[i + 1].clone());
                    i += 1;
                }
            }
            "time" => {
                if i + 1 < tokens.len() {
                    time = Some(tokens[i + 1].clone());
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let task = match task {
        Some(t) => t,
        None => {
            return (
                false,
                "Task does not exist".to_string()
            );
        }
    };
    let mut date = "Not Defined".to_string();
    if let Some(t) = time {
        match NaiveDate::parse_from_str(&t, "%d-%m-%Y") {
            Ok(_) => {
                date = t.to_string();
            }
            Err(e) => {
                return (false, e.to_string());
            }
        }
    }

    add_to_json(path, &task, &date)
}

fn main() {
    let path = "src/todo.json";
    
    // Create todo.json file it it does not exist
    let (result, message) = create_file(path);
    if !result {
        println!("Failed to create file, {}", message);
        return;
    }

    loop {
        let mut command = String::from("");
        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");

        
        let command = command.trim();

        if command.len() == 0 {
            println!("Please enter a command.");
            continue;
        }

        let mut first_word = String::from("");
        for c in command.chars() {
            if c == ' ' {
                break;
            }
            first_word.push(c);
        }

        first_word = first_word.to_lowercase();

        if first_word == "quit" || first_word == "exit" {
            println!("Exiting the program...");
            break;
        } else if first_word == "add" {
            let (_, message) = add_task(command, path);
            println!("{}", message);
        } else if first_word == "fin" {
            // add logic to mark a task as done
            // format: fin id="task-id"

        } else if first_word == "show" {
            // add logic to show list of all tasks
            // format: show

        } else {
            println!("Please enter a valid command");
        }
    }
}
