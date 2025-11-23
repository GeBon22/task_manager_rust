#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_task_creation() {
        let task = Task::new(1, String::from("Test Task"), String::from("This is a test."), NaiveDate::from_ymd(2023, 12, 31));
        assert_eq!(task.id, 1);
        assert_eq!(task.title, "Test Task");
        assert_eq!(task.is_completed, false);
    }
}
