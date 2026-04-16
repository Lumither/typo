pub mod english;

use crate::edit::EditOp;

pub trait Dictionary: Send + Sync {
    fn contains(&self, word: &str) -> bool;
    fn frequency(&self, word: &str) -> Option<f32>;
    fn words(&self) -> Box<dyn Iterator<Item = &str> + '_>;
}

#[derive(Debug, Clone)]
pub struct Suggestion {
    pub word: String,
    pub distance: u32,
    pub ops: Vec<EditOp>,
    pub frequency: Option<f32>,
}

pub trait TypoMatcher {
    fn suggest(&self, input: &str, limit: usize) -> Vec<Suggestion>;
}
