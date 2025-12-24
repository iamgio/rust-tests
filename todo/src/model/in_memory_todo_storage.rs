use std::collections::HashMap;

use crate::model::todo_storage::TodoStorage;

pub struct InMemoryTodoStorage {
    todos: HashMap<u32, super::todo::Todo>,
}

impl InMemoryTodoStorage {
    pub fn new() -> Self {
        Self {
            todos: HashMap::new(),
        }
    }

    fn next_id(&self) -> u32 {
        self.todos.len() as u32 + 1
    }
}

impl TodoStorage for InMemoryTodoStorage {
    fn add(&mut self, title: &str) -> super::todo::Todo {
        let todo = super::todo::Todo {
            id: self.next_id(),
            title: title.to_string(),
            completed: false,
        };
        self.todos.insert(todo.id, todo.clone());
        todo
    }

    fn get(&mut self, id: u32) -> Option<super::todo::Todo> {
        self.todos.get(&id).cloned()
    }

    fn list(&self) -> Vec<super::todo::Todo> {
        self.todos.values().cloned().collect()
    }

    fn complete(&mut self, id: u32) -> Option<super::todo::Todo> {
        self.todos.get_mut(&id).map(|t| {
            t.completed = true;
            t.clone()
        })
    }
}
