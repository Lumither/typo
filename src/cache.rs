use crate::bktree::BkTree;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const TREE_FORMAT_VERSION: u32 = 1;

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

pub fn cache_dir() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("TYPO_CACHE_DIR")
        && !p.is_empty()
    {
        return Some(PathBuf::from(p));
    }
    if let Ok(p) = std::env::var("XDG_CACHE_HOME")
        && !p.is_empty()
    {
        return Some(PathBuf::from(p).join("typo"));
    }
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".cache").join("typo"))
}

pub fn cache_file_for(dict_bytes: &[u8]) -> Option<PathBuf> {
    let dir = cache_dir()?;
    let h = fnv1a_64(dict_bytes);
    Some(dir.join(format!("english-v{TREE_FORMAT_VERSION}-{h:016x}.bk")))
}

pub fn load_tree(path: &Path) -> Option<BkTree> {
    let bytes = fs::read(path).ok()?;
    bincode::serde::decode_from_slice::<BkTree, _>(&bytes, bincode::config::standard())
        .ok()
        .map(|(t, _)| t)
}

pub fn save_tree(path: &Path, tree: &BkTree) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "cache path has no parent"))?;
    fs::create_dir_all(parent)?;

    let bytes = bincode::serde::encode_to_vec(tree, bincode::config::standard())
        .map_err(io::Error::other)?;

    let pid = std::process::id();
    let tmp = parent.join(format!(
        ".{}-{pid}.tmp",
        path.file_name().unwrap().to_string_lossy()
    ));
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all().ok();
    }
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            Err(e)
        }
    }
}
