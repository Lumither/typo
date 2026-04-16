use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditOp {
    Match,
    Substitute,
    Insert,
    Delete,
    Transpose,
}

pub fn graphemes(s: &str) -> Vec<&str> {
    s.graphemes(true).collect()
}

pub fn distance(a: &str, b: &str) -> u32 {
    distance_g(&graphemes(a), &graphemes(b))
}

pub fn distance_g(a: &[&str], b: &[&str]) -> u32 {
    let n = a.len();
    let m = b.len();
    if n == 0 {
        return m as u32;
    }
    if m == 0 {
        return n as u32;
    }

    let mut prev2: Vec<u32> = vec![0; m + 1];
    let mut prev: Vec<u32> = (0..=m as u32).collect();
    let mut curr: Vec<u32> = vec![0; m + 1];

    for i in 1..=n {
        curr[0] = i as u32;
        for j in 1..=m {
            let cost = u32::from(a[i - 1] != b[j - 1]);
            let mut best = prev[j] + 1;
            best = best.min(curr[j - 1] + 1);
            best = best.min(prev[j - 1] + cost);
            if i >= 2 && j >= 2 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(prev2[j - 2] + 1);
            }
            curr[j] = best;
        }
        std::mem::swap(&mut prev2, &mut prev);
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[m]
}

pub fn align(a: &str, b: &str) -> (u32, Vec<EditOp>) {
    align_g(&graphemes(a), &graphemes(b))
}

pub fn align_g(a: &[&str], b: &[&str]) -> (u32, Vec<EditOp>) {
    let n = a.len();
    let m = b.len();

    let mut d = vec![vec![0u32; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i as u32;
    }
    for (j, v) in d[0].iter_mut().enumerate() {
        *v = j as u32;
    }
    for i in 1..=n {
        for j in 1..=m {
            let cost = u32::from(a[i - 1] != b[j - 1]);
            let mut best = d[i - 1][j] + 1;
            best = best.min(d[i][j - 1] + 1);
            best = best.min(d[i - 1][j - 1] + cost);
            if i >= 2 && j >= 2 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = best;
        }
    }

    let mut ops: Vec<EditOp> = Vec::with_capacity(n + m);
    let mut i = n;
    let mut j = m;
    while i > 0 || j > 0 {
        if i >= 2
            && j >= 2
            && a[i - 1] == b[j - 2]
            && a[i - 2] == b[j - 1]
            && d[i][j] == d[i - 2][j - 2] + 1
        {
            ops.push(EditOp::Transpose);
            ops.push(EditOp::Transpose);
            i -= 2;
            j -= 2;
        } else if i > 0 && j > 0 && a[i - 1] == b[j - 1] && d[i][j] == d[i - 1][j - 1] {
            ops.push(EditOp::Match);
            i -= 1;
            j -= 1;
        } else if i > 0 && j > 0 && d[i][j] == d[i - 1][j - 1] + 1 {
            ops.push(EditOp::Substitute);
            i -= 1;
            j -= 1;
        } else if j > 0 && d[i][j] == d[i][j - 1] + 1 {
            ops.push(EditOp::Insert);
            j -= 1;
        } else if i > 0 && d[i][j] == d[i - 1][j] + 1 {
            ops.push(EditOp::Delete);
            i -= 1;
        } else {
            break;
        }
    }
    ops.reverse();
    (d[n][m], ops)
}

pub fn all_match(len: usize) -> Vec<EditOp> {
    vec![EditOp::Match; len]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn visible_len(ops: &[EditOp]) -> usize {
        ops.iter().filter(|o| **o != EditOp::Delete).count()
    }

    #[test]
    fn distance_basic() {
        assert_eq!(distance("", ""), 0);
        assert_eq!(distance("a", ""), 1);
        assert_eq!(distance("", "a"), 1);
        assert_eq!(distance("kitten", "sitting"), 3);
    }

    #[test]
    fn distance_transposition() {
        assert_eq!(distance("teh", "the"), 1);
        assert_eq!(distance("hte", "the"), 1);
        assert_eq!(distance("recieve", "receive"), 1);
    }

    #[test]
    fn align_exact_match() {
        let (d, ops) = align("the", "the");
        assert_eq!(d, 0);
        assert_eq!(ops, vec![EditOp::Match, EditOp::Match, EditOp::Match]);
    }

    #[test]
    fn align_transposition_recieve() {
        let (d, ops) = align("recieve", "receive");
        assert_eq!(d, 1);
        assert_eq!(visible_len(&ops), 7);
        assert_eq!(
            ops,
            vec![
                EditOp::Match,
                EditOp::Match,
                EditOp::Match,
                EditOp::Transpose,
                EditOp::Transpose,
                EditOp::Match,
                EditOp::Match,
            ]
        );
    }

    #[test]
    fn align_transposition_teh() {
        let (d, ops) = align("teh", "the");
        assert_eq!(d, 1);
        assert_eq!(
            ops,
            vec![EditOp::Match, EditOp::Transpose, EditOp::Transpose]
        );
    }

    #[test]
    fn align_transposition_hte() {
        let (d, ops) = align("hte", "the");
        assert_eq!(d, 1);
        assert_eq!(
            ops,
            vec![EditOp::Transpose, EditOp::Transpose, EditOp::Match]
        );
    }

    #[test]
    fn align_insertion() {
        let (d, ops) = align("acommodate", "accommodate");
        assert_eq!(d, 1);
        assert_eq!(visible_len(&ops), "accommodate".len());
        let inserts = ops.iter().filter(|o| **o == EditOp::Insert).count();
        assert_eq!(inserts, 1);
    }

    #[test]
    fn align_substitution() {
        let (d, ops) = align("cat", "bat");
        assert_eq!(d, 1);
        assert_eq!(ops, vec![EditOp::Substitute, EditOp::Match, EditOp::Match]);
    }

    #[test]
    fn align_deletion() {
        let (d, ops) = align("cats", "cat");
        assert_eq!(d, 1);
        let deletes = ops.iter().filter(|o| **o == EditOp::Delete).count();
        assert_eq!(deletes, 1);
        assert_eq!(visible_len(&ops), 3);
    }

    #[test]
    fn align_empty_cases() {
        let (d, ops) = align("", "abc");
        assert_eq!(d, 3);
        assert_eq!(ops, vec![EditOp::Insert, EditOp::Insert, EditOp::Insert]);

        let (d, ops) = align("abc", "");
        assert_eq!(d, 3);
        assert_eq!(ops, vec![EditOp::Delete, EditOp::Delete, EditOp::Delete]);
    }
}
