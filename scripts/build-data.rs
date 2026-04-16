use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;

use typo::bktree::BkTree;
use typo::dict::english::EnglishData;

fn is_word_char(c: char) -> bool {
    c.is_alphabetic() || c == '\'' || c == '-'
}

fn normalize_scowl(line: &str) -> Option<String> {
    let t = line.trim();
    if t.is_empty() || t.len() < 2 {
        return None;
    }
    if !t.chars().all(is_word_char) {
        return None;
    }
    Some(t.to_lowercase())
}

fn load_scowl(path: &Path) -> Vec<String> {
    let f = fs::File::open(path).expect("open scowl");
    let rdr = BufReader::new(f);
    let mut out: Vec<String> = Vec::new();
    for line in rdr.lines() {
        let Ok(line) = line else { continue };
        if let Some(w) = normalize_scowl(&line) {
            out.push(w);
        }
    }
    out.sort();
    out.dedup();
    out
}

fn load_wordfreq(path: &Path) -> HashMap<String, f32> {
    let f = fs::File::open(path).expect("open wordfreq");
    let rdr = BufReader::new(f);
    let mut map: HashMap<String, f32> = HashMap::new();
    for line in rdr.lines().map_while(Result::ok) {
        let mut it = line.splitn(2, '\t');
        let w = match it.next() {
            Some(s) => s.trim(),
            None => continue,
        };
        let Some(z) = it.next().and_then(|s| s.trim().parse::<f32>().ok()) else {
            continue;
        };
        if w.is_empty() || !w.chars().all(is_word_char) {
            continue;
        }
        map.insert(w.to_lowercase(), z);
    }
    map
}

fn main() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let scowl_path = repo_root.join("scripts/raw/scowl.txt");
    let freq_path = repo_root.join("scripts/raw/wordfreq-en.tsv");
    let dict_out = repo_root.join("data/english.bin");
    let tree_out = repo_root.join("data/english-tree.bin");

    eprintln!("reading SCOWL    {}", scowl_path.display());
    let scowl = load_scowl(&scowl_path);
    eprintln!("  {} SCOWL entries", scowl.len());

    eprintln!("reading wordfreq {}", freq_path.display());
    let freqs = load_wordfreq(&freq_path);
    eprintln!("  {} frequency entries", freqs.len());

    let mut words: Vec<String> = Vec::with_capacity(scowl.len());
    let mut out_freqs: Vec<f32> = Vec::with_capacity(scowl.len());
    for w in scowl {
        if let Some(&z) = freqs.get(&w) {
            words.push(w);
            out_freqs.push(z);
        }
    }
    eprintln!("  {} words after intersection", words.len());

    assert!(
        words.len() > 10_000,
        "intersection suspiciously small: {}",
        words.len()
    );

    let data = EnglishData {
        words: words.clone(),
        freqs: out_freqs,
    };

    fs::create_dir_all(dict_out.parent().unwrap()).expect("mkdir data/");
    let dict_bytes = bincode::serde::encode_to_vec(&data, bincode::config::standard())
        .expect("encode english.bin");
    fs::write(&dict_out, &dict_bytes).expect("write english.bin");
    eprintln!("wrote {} ({} bytes)", dict_out.display(), dict_bytes.len());

    eprintln!("building BK-tree from {} words...", words.len());
    let t0 = std::time::Instant::now();
    let tree = BkTree::from_words(words);
    eprintln!("  built in {:?}", t0.elapsed());
    let tree_bytes = bincode::serde::encode_to_vec(&tree, bincode::config::standard())
        .expect("encode english-tree.bin");
    fs::write(&tree_out, &tree_bytes).expect("write english-tree.bin");
    eprintln!("wrote {} ({} bytes)", tree_out.display(), tree_bytes.len());
}
