use crate::model::todo::Todo;

pub trait TodoStorage {
    fn add(&mut self, title: &str) -> Todo;
    fn get(&mut self, id: u32) -> Option<Todo>;
    fn list(&self) -> Vec<Todo>;
    fn complete(&mut self, id: u32) -> Option<Todo>;
}