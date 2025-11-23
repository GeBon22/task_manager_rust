use chrono::{NaiveDate, ParseError};
use serde::{Serialize, Deserialize}; 
use std::fs::File;
use std::error::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub due_date: NaiveDate,
    pub is_completed: bool,
}


impl Task {
    pub fn new(id: u32, title: String, description: String, due_date: NaiveDate) -> Self {
        Task {
            id, 
            title,
            description,
            due_date,
            is_completed: false
        }
    }
}

pub fn save_tasks_to_csv(tasks: &Vec<Task>, file_path: &str) -> Result<(), Box<dyn Error>> {
    let mut wtr = csv::Writer::from_writer(File::create(file_path)?);
    for task in tasks {
        wtr.serialize(task)?;
    }
    wtr.flush()?;
    Ok(())
}

pub fn load_tasks_from_csv(file_path: &str) -> Result<Vec<Task>, Box<dyn Error>> {
    let mut tasks = Vec::new();
    let mut rdr = csv::Reader::from_reader(File::open(file_path)?);
    
    for result in rdr.deserialize() {
        let task: Task = result?;
        tasks.push(task);
    }
    
    Ok(tasks)
}