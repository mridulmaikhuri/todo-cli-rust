use std::{io, fs};
use std::path::Path;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]

struct Task {
    id: usize,
    task: String,
    date: Option<NaiveDate>,
    completed: bool
}

fn create_file(path: &str) -> Result<(), String> {
    if !Path::new(path).exists() {
        return match fs::write(path, "[]") {
            Ok(_) => Ok(()),
            Err(e) => Err(e.to_string())
        }
    } else {
        Ok(())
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
                    tokens.push(std::mem::take(&mut current));
                }
            }
            ' ' => {
                if in_quotes {
                    current.push(c);
                } else if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current).to_lowercase());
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

fn add_to_json(path: &str, task: String, date: Option<NaiveDate>) -> Result<String, String> {
    // read existing json
    let content = match fs::read_to_string(path) {
        Ok(data) => data,
        Err(_) => "[]".to_string(),
    };

    // json -> vec<task>
    let mut tasks: Vec<Task> = match serde_json::from_str
    (&content) {
        Ok(data) => data,
        Err(e) => return Err(e.to_string()),
    };

    let next_id = tasks.last().map_or(1, |t| t.id + 1);

    // add new task
    tasks.push(Task {
        id: next_id,
        task: task,
        date,
        completed: false
    });

    // vec<task> -> json
    let updated_json = match serde_json::to_string_pretty(&tasks) {
        Ok(data) => data,
        Err(e) => return Err(e.to_string()),
    };

    // write back to file
    match fs::write(path, updated_json) {
        Ok(_) => Ok("Entry added successfully".to_string()),
        Err(e) => Err(e.to_string()),
    }
}

fn add_task(tokens: &[String], path: &str) -> Result<String, String> {
    // format: add task "comlete rust project" time "27-05-2026"
    // format: add time "27-05-2026" task "medidate"
    // date => DD-MM-YYYY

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
            return Err("Task does not exist".to_string());
        }
    };
    let date = match time {
        Some(t) => {
            match NaiveDate::parse_from_str(&t, "%d-%m-%Y") {
                Ok(date) => Some(date),
                Err(e) => {
                    return Err(e.to_string());
                }
            }
        }
        None => None
    };

    add_to_json(path, task, date)
}

fn mark_task_as_done(path: &str, tokens: &[String]) -> Result<String, String> {
    if tokens.len() <= 2 || tokens[1] != "id" {
        return Err("Invalid syntax for command".to_string());
    }

    let id: usize = match tokens[2].parse::<usize>() {
        Ok(n) => n,
        Err(e) => return Err(e.to_string()),
    };
    
    let content = match fs::read_to_string(path) {
        Ok(data) => data,
        Err(e) => return Err(e.to_string())
    };

    let mut tasks: Vec<Task> = match serde_json::from_str(&content) {
        Ok(data) => data,
        Err(e) => return Err(e.to_string()),
    };

    for task in &mut tasks {
        if task.id == id {
            if task.completed {
                return Ok("Task is already marked as done".to_string());
            } else {
                task.completed = true;
                let updated_json = match serde_json::to_string_pretty
                (&tasks) {
                    Ok(data) => data,
                    Err(e) => return Err(e.to_string()),
                };
                match fs::write(path, updated_json) {
                    Ok(_) => return Ok("Task marked as done".to_string()),
                    Err(e) => return Err(e.to_string()),
                };
            }
        }
    }

    return Err("Task with given id not found".to_string());
}

fn show_task(path: &str) -> Result<(),String> {
    let content = match fs::read_to_string(path) {
        Ok(data) => data,
        Err(e) => return Err(e.to_string())
    };
    let tasks: Vec<Task> = match serde_json::from_str(&content) {
        Ok(data) => data,
        Err(e) => return Err(e.to_string())
    };

    for task in tasks {
        if task.completed {
            continue;
        }
        let date = match task.date {
            Some(date) => date.to_string(),
            None => "Not Defined".to_string(),
        };
        println!("{} {} {:#?} {}", task.id, task.task, date, task.completed);
    }

    return Ok(())
}

fn main() {
    let path = "src/todo.json";
    
    // Create todo.json file it it does not exist
    match create_file(path) {
        Ok(_) => {},
        Err(e) => {
            println!("Failed to create file, {}", e);
            return;
        }
    }

    loop {
        let mut command = String::from("");
        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line");
        let command = command.trim();

        let tokens = match tokenize(command) {
            Ok(t) => t,
            Err(e) => {
                println!("{}", e);
                continue;
            }
        };
        println!("{:?}", tokens);

        if tokens.is_empty() {
            println!("Please enter a command.");
            continue;
        }

        if tokens[0] == "quit" || tokens[0] == "exit" {
            println!("Exiting the program...");
            break;
        } else if tokens[0] == "add" {
            match add_task(&tokens, path) {
                Ok(d) => println!("{}", d),
                Err(e) => println!("{}", e),
            }
        } else if tokens[0] == "fin" {
            // add logic to mark a task as done
            // format: fin id="task-id"
            match mark_task_as_done(path, &tokens) {
                Ok(m) => println!("{}", m),
                Err(e) => println!("{}", e)
            }
        } else if tokens[0] == "show" {
            // add logic to show list of all tasks
            // format: show
            match show_task(path) {
                Ok(()) => {},
                Err(e) => println!("{}", e)
            };
        } else {
            println!("Please enter a valid command");
        }
    }
}
