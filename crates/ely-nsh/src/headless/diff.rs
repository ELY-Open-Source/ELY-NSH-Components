//! The rows of a line diff between two texts, by the histogram diff with git's line heuristic, as NSH's DiffView computes it.

use imara_diff::{Algorithm, Diff, InternedInput};

/// What happened to a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// In both texts.
    Same,
    /// Only in the new text.
    Added,
    /// Only in the old text.
    Removed,
}

/// One line of the diff: its numbers in the old and new text (from 1) where it has them, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub kind: Kind,
    pub old: Option<u32>,
    pub new: Option<u32>,
    pub text: String,
}

/// Every line of both texts in reading order: unchanged lines once, each change's removed lines before its added lines.
pub fn rows(old: &str, new: &str) -> Vec<Row> {
    let input = InternedInput::new(old, new);
    let mut diff = Diff::compute(Algorithm::Histogram, &input);
    diff.postprocess_lines(&input);
    let text = |tokens: &[imara_diff::Token], at: u32| -> String {
        input.interner[tokens[at as usize]]
            .trim_end_matches(['\n', '\r'])
            .to_owned()
    };
    let row = |kind, old: Option<u32>, new: Option<u32>, text| Row {
        kind,
        old: old.map(|o| o + 1),
        new: new.map(|n| n + 1),
        text,
    };
    let (mut o, mut n) = (0_u32, 0_u32);
    let mut out = Vec::new();
    let same_until = |out: &mut Vec<Row>, o: &mut u32, n: &mut u32, end: u32| {
        while *o < end {
            out.push(row(Kind::Same, Some(*o), Some(*n), text(&input.before, *o)));
            *o += 1;
            *n += 1;
        }
    };
    for hunk in diff.hunks() {
        same_until(&mut out, &mut o, &mut n, hunk.before.start);
        out.extend(
            hunk.before
                .clone()
                .map(|i| row(Kind::Removed, Some(i), None, text(&input.before, i))),
        );
        out.extend(
            hunk.after
                .clone()
                .map(|i| row(Kind::Added, None, Some(i), text(&input.after, i))),
        );
        o = hunk.before.end;
        n = hunk.after.end;
    }
    same_until(&mut out, &mut o, &mut n, input.before.len() as u32);
    out
}

/// The rows side by side: unchanged lines on both sides, each change's removed lines beside its added lines, the shorter side padded.
pub fn split(rows: &[Row]) -> Vec<(Option<Row>, Option<Row>)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < rows.len() {
        if rows[i].kind == Kind::Same {
            out.push((Some(rows[i].clone()), Some(rows[i].clone())));
            i += 1;
            continue;
        }
        let removed: Vec<Row> = rows[i..]
            .iter()
            .take_while(|r| r.kind == Kind::Removed)
            .cloned()
            .collect();
        i += removed.len();
        let added: Vec<Row> = rows[i..]
            .iter()
            .take_while(|r| r.kind == Kind::Added)
            .cloned()
            .collect();
        i += added.len();
        for k in 0..removed.len().max(added.len()) {
            out.push((removed.get(k).cloned(), added.get(k).cloned()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(rows: &[Row]) -> Vec<(Kind, Option<u32>, Option<u32>, &str)> {
        rows.iter()
            .map(|r| (r.kind, r.old, r.new, r.text.as_str()))
            .collect()
    }

    #[test]
    fn a_changed_line_reads_as_removed_then_added_between_unchanged_lines() {
        let r = rows("a\nb\nc\n", "a\nB\nc\nd\n");
        assert_eq!(
            kinds(&r),
            [
                (Kind::Same, Some(1), Some(1), "a"),
                (Kind::Removed, Some(2), None, "b"),
                (Kind::Added, None, Some(2), "B"),
                (Kind::Same, Some(3), Some(3), "c"),
                (Kind::Added, None, Some(4), "d"),
            ]
        );
    }

    #[test]
    fn split_pairs_removed_with_added_and_pads_the_shorter_side() {
        let s = split(&rows("a\nb\nc\n", "a\nB\nc\nd\n"));
        let sides: Vec<_> = s
            .iter()
            .map(|(l, r)| {
                (
                    l.as_ref().map(|x| x.text.as_str()),
                    r.as_ref().map(|x| x.text.as_str()),
                )
            })
            .collect();
        assert_eq!(
            sides,
            [
                (Some("a"), Some("a")),
                (Some("b"), Some("B")),
                (Some("c"), Some("c")),
                (None, Some("d")),
            ]
        );
    }

    #[test]
    fn equal_texts_are_all_unchanged() {
        assert!(
            rows("x\r\ny", "x\r\ny")
                .iter()
                .all(|r| r.kind == Kind::Same)
        );
        assert!(rows("", "").is_empty());
    }
}
