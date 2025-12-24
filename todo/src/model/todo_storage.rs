use model::todo::Todo;

pub trait TodoStorage {
    fn add(&mut self, title: &str) -> Todo;
    fn get(&mut self, id: u32) -> Option<Todo>;
    fn complete(&mut self, id: u32) -> bool;
}