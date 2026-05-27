use std::{io, fs};
use std::fs::File;
use std::path::Path;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]

struct Task {
    id: usize,
    task: String,
    date: String,
}

fn add_to_json(path: &str, task: &str, date: &str) -> bool {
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
        Err(_) => return false,
    };

    let task_len = tasks.len();

    // add new task
    tasks.push(Task {
        id: task_len + 1,
        task: task.to_string(),
        date: date.to_string(),
    });

    // vec<task> -> json
    let updated_json = match serde_json::to_string_pretty(&tasks) {
        Ok(data) => data,
        Err(_) => return false,
    };

    // write back to file
    match fs::write(path, updated_json) {
        Ok(_) => true,
        Err(_) => false,
    }
}

fn main() {
    // Create todo.json file it it does not exist

    let path = "src/todo.json";

    if !Path::new(path).exists() {
        match File::create(path) {
            Ok(_) => println!("File Created"),
            Err(e) => println!("Failed to create file: {}", e),
        }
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
            // add logic to add a task
            // format: add task "comlete rust project" time "27-05-2026"

            let task_start = match command.find("task \"") {
                Some(idx) => idx + 6,
                None => {
                    println!("task not found");
                    continue;
                }
            };
            let task_end = match command[task_start..].find('"') {
                Some(idx) => task_start + idx,
                None => {
                    println!("Closing quote (\") for task not found");
                    continue;
                }
            };

            let task = &command[task_start..task_end];

            let time_start = match command.find("time \"") {
                Some(idx) => idx + 6,
                None => command.len()
            };

            if time_start == command.len() {
                let res = add_to_json(path, task, "Not Defined");
                match res {
                    true => println!("Task added successfully."),
                    false => println!("Failed to add task."),
                }
            } else {
                let time_end = match command[time_start..].find('"') {
                    Some(idx) => time_start + idx,
                    None => command.len(),
                };

                if time_end == command.len() {
                    println!("time is missing closing quote(\")");
                } else if time_start == task_end {
                    println!("task is missing closing quote(\")");
                } else if time_end == task_start {
                    println!("time is missing closing quote(\")");
                } else {
                    let date = &command[time_start..time_end];
                    let res = add_to_json(path, task, date);
                    match res {
                        true => println!("Task added successfully."),
                        false => println!("Failed to add task."),
                    }
                }
            }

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
