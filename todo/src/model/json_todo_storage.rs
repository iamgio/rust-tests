use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use crate::model::todo::Todo;
use crate::model::todo_storage::TodoStorage;

pub struct JsonTodoStorage {
    path: PathBuf,
    todos: HashMap<u32, Todo>,
}

impl JsonTodoStorage {
    pub fn new(path: PathBuf) -> Self {
        let todos = Self::load_from_file(&path).unwrap_or_default();
        Self { path, todos }
    }

    fn load_from_file(path: &PathBuf) -> Option<HashMap<u32, Todo>> {
        let content = fs::read_to_string(path).ok()?;
        let todos: Vec<Todo> = serde_json::from_str(&content).ok()?;
        Some(todos.into_iter().map(|t| (t.id, t)).collect())
    }

    fn save_to_file(&self) {
        let todos: Vec<&Todo> = self.todos.values().collect();
        if let Ok(json) = serde_json::to_string_pretty(&todos) {
            let _ = fs::write(&self.path, json);
        }
    }

    fn next_id(&self) -> u32 {
        self.todos.keys().max().copied().unwrap_or(0) + 1
    }
}

impl TodoStorage for JsonTodoStorage {
    fn add(&mut self, title: &str) -> Todo {
        let todo = Todo {
            id: self.next_id(),
            title: title.to_string(),
            completed: false,
        };
        self.todos.insert(todo.id, todo.clone());
        self.save_to_file();
        todo
    }

    fn get(&mut self, id: u32) -> Option<Todo> {
        self.todos.get(&id).cloned()
    }

    fn list(&self) -> Vec<Todo> {
        let mut todos: Vec<Todo> = self.todos.values().cloned().collect();
        todos.sort_by_key(|t| t.id);
        todos
    }

    fn complete(&mut self, id: u32) -> Option<Todo> {
        let todo = self.todos.get_mut(&id).map(|t| {
            t.completed = true;
            t.clone()
        });
        if todo.is_some() {
            self.save_to_file();
        }
        todo
    }
}
