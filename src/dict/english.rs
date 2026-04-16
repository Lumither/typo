use super::Dictionary;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};

pub const BUNDLED: &[u8] = include_bytes!("../../data/english.bin");

#[cfg(feature = "embed-tree")]
pub const BUNDLED_TREE: &[u8] = include_bytes!("../../data/english-tree.bin");

#[derive(Serialize, Deserialize, Debug)]
pub struct EnglishData {
    pub words: Vec<String>,
    pub freqs: Vec<f32>,
}

pub struct EnglishDictionary {
    data: EnglishData,
    index: FxHashMap<String, usize>,
}

impl EnglishDictionary {
    pub fn from_bundled() -> Result<Self, bincode::error::DecodeError> {
        let (data, _): (EnglishData, usize) =
            bincode::serde::decode_from_slice(BUNDLED, bincode::config::standard())?;
        Ok(Self::from_data(data))
    }

    pub fn from_data(data: EnglishData) -> Self {
        let mut index = FxHashMap::default();
        index.reserve(data.words.len());
        for (i, w) in data.words.iter().enumerate() {
            index.insert(w.clone(), i);
        }
        Self { data, index }
    }

    pub fn word_count(&self) -> usize {
        self.data.words.len()
    }
}

impl Dictionary for EnglishDictionary {
    fn contains(&self, word: &str) -> bool {
        self.index.contains_key(word)
    }

    fn frequency(&self, word: &str) -> Option<f32> {
        self.index.get(word).map(|&i| self.data.freqs[i])
    }

    fn words(&self) -> Box<dyn Iterator<Item = &str> + '_> {
        Box::new(self.data.words.iter().map(String::as_str))
    }
}
