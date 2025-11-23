mod task;

use task::Task;
use std::io::{self, Write};
use chrono::NaiveDate;


fn main() {
    let mut tasks:  Vec<Task> = Vec::new();

    loop {
        println!("1. Add Task\n2. View Tasks\n3. Complete Task\n4. Remove Task\n5. Exit");
        print!("Enter choice: ");
        io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();
        let choice: u32 = choice.trim().parse().unwrap();

        match choice {
            1 => {
                let mut title= String::new();
                let mut description = String::new();
                let mut due_date_input = String::new();

                print!("Enter task title: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut title).unwrap();

                print!("Enter task description: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut description).unwrap();

                print!("Enter due date (YYYY-MM_DD: ");
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut due_date_input).unwrap();

                match NaiveDate::parse_from_str(&due_date_input.trim(), "%Y-%m-%d") {
                    Ok(due_date) => {
                        let task = Task::new(tasks.len() as u32 + 1, title.trim().to_string(), description.trim().to_string(), due_date);
                        tasks.push(task);
                    }
                    Err(_) => println!("Invalid date format!"),
                }

            }
            2 => {
                for task in &tasks {
                    println!(
                        "ID: {}, Title: {}, Description: {}, Due Date: {}, Completed: {}",
                        task.id, task.title, task.description, task.due_date, task.is_completed
                    );
                }
            }
            3 => break,
            _ => println!("Invalid choice!"),
        }
    }


}
