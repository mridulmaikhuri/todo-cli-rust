# To-Do List Application

A command-line to-do list manager written in Rust. This application helps you organize and track your tasks with optional due dates, all stored persistently in JSON format.

## Features

- ✅ **Add Tasks**: Create new tasks with optional due dates
- ✅ **Mark Complete**: Mark tasks as done once completed
- ✅ **View Tasks**: Display all tasks, completed tasks, or pending tasks
- ✅ **Delete Tasks**: Remove tasks by ID
- ✅ **Edit Tasks**: Update task descriptions, dates, or status
- ✅ **Persistent Storage**: Tasks are saved to a JSON file for data persistence
- ✅ **Date Support**: Optionally assign due dates to tasks (DD-MM-YYYY format)

## Installation

### Prerequisites

- Rust (1.70 or later)
- Cargo

### Build

```bash
cargo build --release
```

### Run

```bash
cargo run
```

## Usage

The application uses a command-based interface. Enter commands as text prompts:

### Add a Task

Add a task with optional due date:

```
add task "Complete rust project" time "27-05-2026"
add task "Read documentation"
add time "15-06-2026" task "Meditate"
```

**Command Format**: `add task "<description>" [time "<DD-MM-YYYY>"]`

- Date format is required to be: **DD-MM-YYYY**
- Date is optional; omit the `time` parameter if not needed

### Mark Task as Done

Mark a task as completed using its ID:

```
fin id 1
fin id 3
```

**Command Format**: `fin id <task-id>`

### Show Tasks

Display your tasks with various filters:

```
show          # Show all pending tasks
show all      # Show all tasks (pending and completed)
show comp     # Show only completed tasks
```

**Command Format**: `show [all|comp]`

### Delete a Task

Remove a task by its ID:

```
del id 1
del id 2
```

**Command Format**: `del id <task-id>`

### Edit a Task

Modify an existing task's description, date, or completion status:

```
edit id 1 task "Updated task description"
edit id 2 time "10-06-2026"
edit id 3 status "true"
edit id 1 task "New description" time "15-06-2026" status "false"
```

**Command Format**: `edit id <task-id> [task "<description>"] [time "<DD-MM-YYYY>"] [status "<true|false>"]`

- You can edit one or multiple fields in a single command
- Order of flags does not matter
- All fields are optional, but at least one must be provided

### Exit the Application

```
quit
exit
```

## Data Structure

Tasks are stored in JSON format with the following structure:

```json
{
  "id": 1,
  "task": "Complete rust project",
  "date": "2026-05-27",
  "completed": false
}
```

- **id**: Unique identifier for the task (auto-incremented)
- **task**: Description of the task
- **date**: Optional due date (format: YYYY-MM-DD)
- **completed**: Boolean flag indicating task status

## File Storage

Tasks are persisted in `src/todo.json`. This file is automatically created when you first run the application.

## Example Workflow

```
$ cargo run

add task "Buy groceries" time "05-06-2026"
Task added successfully

add task "Finish project report"
Task added successfully

show
1 Buy groceries 2026-06-05 false
2 Finish project report Not Defined false

edit id 2 time "08-06-2026"
Task with id: 2 successfully edited

fin id 1
Task marked as done

show all
1 Buy groceries 2026-06-05 true
2 Finish project report 2026-06-08 false

del id 1
Task with id: 1 successfully deleted

show
2 Finish project report 2026-06-08 false

quit
Exiting the program...
```

## Dependencies

- **serde**: Serialization/deserialization framework
- **serde_json**: JSON support
- **chrono**: Date and time handling

## Project Structure

```
to-do/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs
│   └── todo.json (created at runtime)
└── target/
```

## Future Improvements

- Task categories or tags
- Task priority levels
- More flexible date formats
- Improved tokenizer for command parsing
- Search/filter by keywords
- Recurring tasks

## License

This project is open source and available under the MIT License.
