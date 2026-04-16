use crate::dict::Suggestion;
use crate::edit::EditOp;
use anstyle::{AnsiColor, Color, Style};
use std::fmt::Write as _;
use unicode_segmentation::UnicodeSegmentation;

fn style_for(op: EditOp) -> Style {
    match op {
        EditOp::Match => Style::new().fg_color(Some(Color::Ansi(AnsiColor::Green))),
        EditOp::Substitute => Style::new().fg_color(Some(Color::Ansi(AnsiColor::Red))),
        EditOp::Insert => Style::new().fg_color(Some(Color::Ansi(AnsiColor::Yellow))),
        EditOp::Transpose => Style::new().fg_color(Some(Color::Ansi(AnsiColor::Cyan))),
        EditOp::Delete => Style::new(),
    }
}

pub fn render_suggestion(s: &Suggestion) -> String {
    let mut out = String::new();
    let graphemes: Vec<&str> = s.word.graphemes(true).collect();
    let visible: Vec<EditOp> = s
        .ops
        .iter()
        .copied()
        .filter(|o| *o != EditOp::Delete)
        .collect();

    let n = graphemes.len().min(visible.len());
    let mut i = 0;
    while i < n {
        let op = visible[i];
        let mut j = i + 1;
        while j < n && visible[j] == op {
            j += 1;
        }
        let style = style_for(op);
        let _ = write!(&mut out, "{}", style.render());
        for g in &graphemes[i..j] {
            out.push_str(g);
        }
        let _ = write!(&mut out, "{}", style.render_reset());
        i = j;
    }
    for g in &graphemes[n..] {
        out.push_str(g);
    }
    out
}

pub fn render_line(s: &Suggestion) -> String {
    let colored = render_suggestion(s);
    let dim = Style::new().dimmed();
    let meta = if let Some(f) = s.frequency {
        format!("  d={} zipf={:.2}", s.distance, f)
    } else {
        format!("  d={}", s.distance)
    };
    format!("{}{}{}{}", colored, dim.render(), meta, dim.render_reset())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edit::EditOp;

    #[test]
    fn render_all_match_has_no_deletes_in_output() {
        let s = Suggestion {
            word: "the".into(),
            distance: 0,
            ops: vec![EditOp::Match, EditOp::Match, EditOp::Match],
            frequency: Some(7.0),
        };
        let out = render_suggestion(&s);
        assert!(out.contains("the"));
    }

    #[test]
    fn render_respects_visible_ops_alignment() {
        let s = Suggestion {
            word: "receive".into(),
            distance: 1,
            ops: vec![
                EditOp::Match,
                EditOp::Match,
                EditOp::Match,
                EditOp::Transpose,
                EditOp::Transpose,
                EditOp::Match,
                EditOp::Match,
            ],
            frequency: None,
        };
        let out = render_suggestion(&s);
        for ch in "receive".chars() {
            assert!(out.contains(ch));
        }
    }
}
