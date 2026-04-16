use crate::bktree::{BkTree, soft_ceiling};
use crate::dict::{Dictionary, Suggestion, TypoMatcher};
use crate::edit::{align, all_match};

pub struct BkTreeMatcher<D: Dictionary> {
    dict: D,
    tree: BkTree,
}

impl<D: Dictionary> BkTreeMatcher<D> {
    pub fn new(dict: D) -> Self {
        let tree = BkTree::from_words(dict.words().map(String::from));
        Self { dict, tree }
    }

    pub fn from_parts(dict: D, tree: BkTree) -> Self {
        Self { dict, tree }
    }

    pub fn dict(&self) -> &D {
        &self.dict
    }
}

impl<D: Dictionary> TypoMatcher for BkTreeMatcher<D> {
    fn suggest(&self, input: &str, limit: usize) -> Vec<Suggestion> {
        let input_norm = input.to_lowercase();
        let ceiling = soft_ceiling(input_norm.chars().count());

        let mut out: Vec<Suggestion> = Vec::new();
        let exact = self.dict.contains(&input_norm);
        if exact {
            let len = input_norm.chars().count();
            out.push(Suggestion {
                word: input_norm.clone(),
                distance: 0,
                ops: all_match(len),
                frequency: self.dict.frequency(&input_norm),
            });
        }

        let neighbors_wanted = if exact {
            limit
        } else {
            limit.saturating_add(4)
        };
        let raw = self
            .tree
            .search_topk(&input_norm, neighbors_wanted, ceiling);

        let mut neighbors: Vec<Suggestion> = raw
            .into_iter()
            .filter(|(w, _)| *w != input_norm)
            .map(|(w, d)| {
                let (_, ops) = align(&input_norm, &w);
                let frequency = self.dict.frequency(&w);
                Suggestion {
                    word: w,
                    distance: d,
                    ops,
                    frequency,
                }
            })
            .collect();

        neighbors.sort_by(|a, b| {
            a.distance
                .cmp(&b.distance)
                .then_with(|| {
                    b.frequency
                        .unwrap_or(f32::NEG_INFINITY)
                        .partial_cmp(&a.frequency.unwrap_or(f32::NEG_INFINITY))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| a.word.cmp(&b.word))
        });

        neighbors.truncate(limit);
        out.extend(neighbors);
        out
    }
}
