use std::{io, fs};
use std::path::Path;
use chrono::{NaiveDate};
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
        tokens.push(current.to_lowercase());
    }

    Ok(tokens)
}

fn load_tasks(path: &str) -> Result<Vec<Task>, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| e.to_string())?;
    
    let tasks: Vec<Task> = serde_json::from_str(&content)
        .map_err(|e| e.to_string())?;

    Ok(tasks)
}

fn save_tasks(path: &str, tasks: &[Task]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(tasks)
        .map_err(|e| e.to_string())?;

    fs::write(path, json)
        .map_err(|e| e.to_string())?;

    Ok(())
}

fn add_to_json(path: &str, task: String, date: Option<NaiveDate>) -> Result<String, String> {
    let mut tasks = load_tasks(path)?;

    let next_id = tasks.last().map_or(1, |t| t.id + 1);
    tasks.push(Task {
        id: next_id,
        task: task,
        date,
        completed: false
    });

    save_tasks(path, &tasks)?;

    Ok("Task added successfully".to_string())
}

fn add_task(tokens: &[String], path: &str) -> Result<String, String> {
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
    if tokens.len() != 3 || tokens[1] != "id" {
        return Err("Invalid syntax for command".to_string());
    }

    let mut tasks = load_tasks(path)?;

    let id: usize = match tokens[2].parse::<usize>() {
        Ok(n) => n,
        Err(e) => return Err(e.to_string()),
    };

    for task in &mut tasks {
        if task.id == id {
            if task.completed {
                return Ok("Task is already marked as done".to_string());
            } else {
                task.completed = true;
                save_tasks(path, &tasks)?;
                return Ok("Task marked as done".to_string());
            }
        }
    }

    return Err("Task with given id not found".to_string());
}

fn show_task(path: &str, tokens: &[String]) -> Result<(),String> {
    let mut show = 0;
    if tokens.len() > 2 {
        return Err(format!("Invalid command."));
    } else if tokens.len() == 2 {
        if tokens[1] == "all" {
            show = 2;
        } else if tokens[1] == "comp" {
            show = 1;
        } else {
            return Err(format!("Unknown flag found, {}", tokens[1]));
        }
    }

    let tasks = load_tasks(path)?;

    for task in tasks {
        if task.completed && show != 0 {
            let date = match task.date {
                Some(date) => date.to_string(),
                None => "Not Defined".to_string(),
            };
            println!("{} {} {:#?} {}", task.id, task.task, date, task.completed);
        } else if !task.completed && show != 1 {
            let date = match task.date {
                Some(date) => date.to_string(),
                None => "Not Defined".to_string(),
            };
            println!("{} {} {:#?} {}", task.id, task.task, date, task.completed);
        }
    }

    return Ok(())
}

fn delete_task(path: &str, tokens: &[String]) -> Result<String, String> {
    if tokens.len() != 3 || tokens[1] != "id" {
        return Err("Invalid syntax for command".to_string());
    }

    let mut tasks = load_tasks(path)?;

    let id: usize = match tokens[2].parse::<usize>() {
        Ok(n) => n,
        Err(e) => return Err(e.to_string()),
    };

    let original_len = tasks.len();

    tasks.retain(|t| t.id != id);

    if tasks.len() == original_len {
        return Err(format!("Task with id: {} not found", id));
    }

    save_tasks(path, &tasks)?;

    Ok(format!("Task with id: {} successfully deleted", id))
}

fn edit_task(path: &str, tokens: &[String]) -> Result<String, String> {
    // format: edit id "<id>" task "<new_task>" time "<new_time" status "<new_status"
    // order of flags does not matter

    let mut id: Option<String> = None;
    let mut task: Option<String> = None;
    let mut time: Option<String> = None;
    let mut status: Option<String> = None;
    let mut i = 0;

    while i < tokens.len() {
        match tokens[i].as_str() {
            "id" => {
                if i + 1 < tokens.len() {
                    id = Some(tokens[i + 1].clone());
                    i += 1;
                }
            }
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
            "status" => {
                if i + 1 < tokens.len() {
                    status = Some(tokens[i + 1].clone());
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let id = match id {
        Some(id) => id.parse::<usize>()
            .map_err(|e| e.to_string())?,
        None => return Err("Missing id".to_string()),
    };

    if task.is_none() && time.is_none() && status.is_none() {
        return Err("Nothing to edit".to_string());
    }

    let mut tasks = load_tasks(path)?;

    for t in &mut tasks {
        if t.id == id {
            if task.is_some() {
                t.task = task.unwrap();
            }
            if time.is_some() {
                t.date = Some(
                    NaiveDate::parse_from_str
                    (&time.unwrap(), "%d-%m-%Y")
                        .map_err(|e| e.to_string())?
                );
            }
            if status.is_some() {
                t.completed = status.unwrap().parse::<bool>()
                    .map_err(|e| e.to_string())?;
            }

            save_tasks(path, &tasks)?;

            return Ok(format!("Task with id: {} successfully edited", id));
        }
    }

    Err(format!("Task with id {} not found", id))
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
        //println!("{:?}", tokens);

        if tokens.is_empty() {
            println!("Please enter a command.");
            continue;
        }

        if tokens[0] == "quit" || tokens[0] == "exit" {
            println!("Exiting the program...");
            break;
        } else if tokens[0] == "add" {
            // format: add task "comlete rust project" time "27-05-2026"
            // format: add time "27-05-2026" task "medidate"
            // date => DD-MM-YYYY
            match add_task(&tokens, path) {
                Ok(d) => println!("{}", d),
                Err(e) => println!("{}", e),
            }
        } else if tokens[0] == "fin" {
            // add logic to mark a task as done
            // format: fin id "task-id"
            match mark_task_as_done(path, &tokens) {
                Ok(m) => println!("{}", m),
                Err(e) => println!("{}", e)
            }
        } else if tokens[0] == "show" {
            // add logic to show list of all tasks
            // format: show, show all, show comp
            match show_task(path, &tokens) {
                Ok(()) => {},
                Err(e) => println!("{}", e)
            };
        } else if tokens[0] == "del" {
            match delete_task(path, &tokens) {
                Ok(m) => println!("{}", m),
                Err(e) => println!("{}", e)
            };
        } else if tokens[0] == "edit" {
            match edit_task(path, &tokens) {
                Ok(m) => println!("{}", m),
                Err(e) => println!("{}", e)
            }
        } else {
            println!("Please enter a valid command");
        }
    }
}
