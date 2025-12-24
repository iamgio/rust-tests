pub trait TodoFormatter {
    fn as_formatted_string(&self) -> String;
}

impl TodoFormatter for crate::model::todo::Todo {
    fn as_formatted_string(&self) -> String {
        format!(
            "[{}] {} - {}",
            self.id,
            if self.completed { "x" } else { " " },
            self.title
        )
    }
}