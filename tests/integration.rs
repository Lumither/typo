use assert_cmd::Command;
use predicates::prelude::*;

fn bin() -> Command {
    Command::cargo_bin("typo").expect("binary built")
}

#[test]
fn suggests_receive_for_recieve() {
    bin()
        .args(["--color=never", "recieve"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("receive"));
}

#[test]
fn valid_word_leads_with_itself() {
    bin()
        .args(["--color=never", "the"])
        .assert()
        .success()
        .stdout(predicate::str::starts_with("the  d=0"));
}

#[test]
fn color_never_emits_no_escape_sequences() {
    let out = bin()
        .args(["--color=never", "recieve"])
        .output()
        .expect("run");
    assert!(out.status.success());
    assert!(
        !out.stdout.contains(&0x1b),
        "stdout should contain no ESC bytes: {:?}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn color_always_emits_escape_sequences() {
    let out = bin()
        .args(["--color=always", "recieve"])
        .output()
        .expect("run");
    assert!(out.status.success());
    assert!(
        out.stdout.contains(&0x1b),
        "stdout should contain ESC bytes: {:?}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn stdin_mode_handles_multiple_words() {
    let assert = bin()
        .args(["--color=never"])
        .write_stdin("teh\nrecieve\n")
        .assert()
        .success();
    let out = assert.get_output();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains("the"), "missing `the` in: {s}");
    assert!(s.contains("receive"), "missing `receive` in: {s}");
}

#[test]
fn gibberish_yields_no_suggestions() {
    bin()
        .args(["--color=never", "xyzzyqkv"])
        .assert()
        .success()
        .stdout(predicate::str::contains("no suggestions"));
}

#[cfg(not(feature = "embed-tree"))]
#[test]
fn cache_is_written_and_reused() {
    use std::fs;
    let tmp = std::env::temp_dir().join(format!("typo-cache-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);

    bin()
        .env("TYPO_CACHE_DIR", &tmp)
        .args(["--color=never", "recieve"])
        .assert()
        .success();

    let entries: Vec<_> = fs::read_dir(&tmp)
        .expect("cache dir exists")
        .filter_map(std::result::Result::ok)
        .collect();
    assert_eq!(entries.len(), 1, "expected exactly one cache file");
    let cache_path = entries[0].path();
    assert!(
        cache_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("english-v")
    );

    let meta_before = fs::metadata(&cache_path).unwrap();

    bin()
        .env("TYPO_CACHE_DIR", &tmp)
        .args(["--color=never", "recieve"])
        .assert()
        .success();

    let meta_after = fs::metadata(&cache_path).unwrap();
    assert_eq!(
        meta_before.modified().unwrap(),
        meta_after.modified().unwrap(),
        "cache file should not be rewritten on warm hit"
    );

    let _ = fs::remove_dir_all(&tmp);
}

#[cfg(not(feature = "embed-tree"))]
#[test]
fn corrupt_cache_recovers() {
    use std::fs;
    let tmp = std::env::temp_dir().join(format!("typo-corrupt-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();
    let corrupt = tmp.join("english-v1-deadbeefdeadbeef.bk");
    fs::write(&corrupt, b"garbage").unwrap();

    bin()
        .env("TYPO_CACHE_DIR", &tmp)
        .args(["--color=never", "recieve"])
        .assert()
        .success()
        .stdout(predicate::str::contains("receive"));

    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn limit_flag_caps_output_lines() {
    let out = bin()
        .args(["--color=never", "-n", "2", "recieve"])
        .output()
        .expect("run");
    let lines = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .count();
    assert!(lines <= 2, "expected <=2 lines, got {lines}");
}
