use crate::edit::distance;
use rustc_hash::FxHashSet;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct BkTree {
    nodes: Vec<Node>,
    root: Option<usize>,
}

#[derive(Serialize, Deserialize)]
struct Node {
    word: String,
    children: Vec<(u32, usize)>,
}

impl BkTree {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            root: None,
        }
    }

    pub fn from_words<I, S>(iter: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut t = Self::new();
        for w in iter {
            t.insert(w.into());
        }
        t
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn insert(&mut self, word: String) {
        if self.root.is_none() {
            self.nodes.push(Node {
                word,
                children: Vec::new(),
            });
            self.root = Some(0);
            return;
        }
        let mut cur = self.root.unwrap();
        loop {
            let d = distance(&word, &self.nodes[cur].word);
            if d == 0 {
                return;
            }
            if let Some(&(_, next)) = self.nodes[cur].children.iter().find(|(dd, _)| *dd == d) {
                cur = next;
            } else {
                let new_idx = self.nodes.len();
                self.nodes.push(Node {
                    word,
                    children: Vec::new(),
                });
                self.nodes[cur].children.push((d, new_idx));
                return;
            }
        }
    }

    pub fn search_within(&self, query: &str, radius: u32) -> Vec<(String, u32)> {
        let mut out: Vec<(String, u32)> = Vec::new();
        if let Some(root) = self.root {
            self.walk(root, query, radius, &mut out);
        }
        out
    }

    fn walk(&self, idx: usize, query: &str, radius: u32, out: &mut Vec<(String, u32)>) {
        let node = &self.nodes[idx];
        let d = distance(query, &node.word);
        if d <= radius {
            out.push((node.word.clone(), d));
        }
        let lo = d.saturating_sub(radius);
        let hi = d.saturating_add(radius);
        for &(cd, child) in &node.children {
            if cd >= lo && cd <= hi {
                self.walk(child, query, radius, out);
            }
        }
    }

    pub fn search_topk(&self, query: &str, k: usize, max_radius: u32) -> Vec<(String, u32)> {
        let mut found: Vec<(String, u32)> = Vec::new();
        let mut seen: FxHashSet<String> = FxHashSet::default();
        for r in 1..=max_radius {
            for (w, d) in self.search_within(query, r) {
                if seen.insert(w.clone()) {
                    found.push((w, d));
                }
            }
            if found.len() >= k {
                break;
            }
        }
        found
    }
}

impl Default for BkTree {
    fn default() -> Self {
        Self::new()
    }
}

pub fn soft_ceiling(len: usize) -> u32 {
    let c = (len / 3) as u32;
    c.max(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> BkTree {
        BkTree::from_words([
            "book", "books", "boo", "boon", "cook", "cake", "cape", "cart", "the", "there",
            "their", "them", "this", "thin",
        ])
    }

    #[test]
    fn search_within_distance_1() {
        let t = fixture();
        let mut got = t.search_within("book", 1);
        got.sort();
        let mut expected: Vec<(String, u32)> = vec![
            ("book".into(), 0),
            ("books".into(), 1),
            ("boo".into(), 1),
            ("boon".into(), 1),
            ("cook".into(), 1),
        ];
        expected.sort();
        assert_eq!(got, expected);
    }

    #[test]
    fn search_topk_stops_early() {
        let t = fixture();
        let got = t.search_topk("book", 2, soft_ceiling("book".len()));
        assert!(got.len() >= 2);
        for (_, d) in &got {
            assert!(*d <= 2);
        }
    }

    #[test]
    fn search_topk_ceiling_small() {
        let t = fixture();
        let got = t.search_topk("xyzz", 5, soft_ceiling("xyzz".len()));
        for (_, d) in &got {
            assert!(*d <= 2);
        }
    }

    #[test]
    fn soft_ceiling_bounds() {
        assert_eq!(soft_ceiling(0), 2);
        assert_eq!(soft_ceiling(3), 2);
        assert_eq!(soft_ceiling(6), 2);
        assert_eq!(soft_ceiling(9), 3);
        assert_eq!(soft_ceiling(12), 4);
    }
}
