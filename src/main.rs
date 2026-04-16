use anstream::println;
use clap::Parser;
use std::io::{self, BufRead, Write};

use typo::bktree::BkTree;
use typo::cli::Args;
use typo::dict::english::EnglishDictionary;
use typo::dict::{Dictionary, TypoMatcher};
use typo::matcher::BkTreeMatcher;
use typo::render::render_line;

fn main() {
    let args = Args::parse();
    anstream::ColorChoice::write_global(args.color.to_anstream());

    let dict = match EnglishDictionary::from_bundled() {
        Ok(d) => d,
        Err(e) => {
            let mut stderr = io::stderr();
            let _ = writeln!(
                stderr,
                "typo: dictionary not built ({e}). Run `cargo run --bin build-data` first."
            );
            std::process::exit(2);
        }
    };

    let tree = load_tree(&dict);
    let matcher = BkTreeMatcher::from_parts(dict, tree);

    if let Some(w) = args.word {
        handle_word(&matcher, &w, args.limit);
    } else {
        let stdin = io::stdin();
        let mut first = true;
        for line in stdin.lock().lines() {
            let Ok(line) = line else { break };
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if !first {
                println!();
            }
            first = false;
            handle_word(&matcher, trimmed, args.limit);
        }
    }
}

#[cfg(feature = "embed-tree")]
fn load_tree(_dict: &EnglishDictionary) -> BkTree {
    use typo::dict::english::BUNDLED_TREE;
    bincode::serde::decode_from_slice::<BkTree, _>(BUNDLED_TREE, bincode::config::standard())
        .expect("embedded BK-tree corrupt — rebuild with `cargo run --bin build-data`")
        .0
}

#[cfg(not(feature = "embed-tree"))]
fn load_tree(dict: &EnglishDictionary) -> BkTree {
    use typo::cache;
    use typo::dict::english::BUNDLED;
    if let Some(path) = cache::cache_file_for(BUNDLED) {
        if let Some(tree) = cache::load_tree(&path) {
            return tree;
        }
        let tree = BkTree::from_words(dict.words().map(String::from));
        if let Err(e) = cache::save_tree(&path, &tree) {
            let _ = writeln!(
                io::stderr(),
                "typo: could not write cache {}: {e}",
                path.display()
            );
        }
        return tree;
    }
    BkTree::from_words(dict.words().map(String::from))
}

fn handle_word<D: Dictionary>(matcher: &BkTreeMatcher<D>, word: &str, limit: usize) {
    let suggestions = matcher.suggest(word, limit);
    if suggestions.is_empty() {
        println!("(no suggestions for `{word}`)");
        return;
    }
    for s in &suggestions {
        println!("{}", render_line(s));
    }
}
