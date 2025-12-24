use todo::{command::{Command, format::TodoFormatter}, model::{in_memory_todo_storage::InMemoryTodoStorage, todo_storage::TodoStorage}};

fn main() {
    let command = Command::from_args();
    let mut storage = InMemoryTodoStorage::new();

    match command {
        Command::Add { description } => {
            let todo = storage.add(&description);
            println!("Added todo: {}", todo.as_formatted_string());
        }
        Command::List => {
            println!("Listing todos");
            let todos = storage.list();
            for todo in todos {
                println!("- {}", todo.as_formatted_string());
            }
        }
        Command::Complete { id } => {
            println!("Completing todo with id: {}", id);
            match storage.complete(id) {
                Some(todo) => println!("Completed todo: {}", todo.as_formatted_string()),
                None => println!("Todo with id {} not found", id),
            }
        }
    }
}
