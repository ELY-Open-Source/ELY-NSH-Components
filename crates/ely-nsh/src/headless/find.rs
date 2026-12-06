//! Find and replace over text: matches are non-overlapping character ranges, found left to right.

/// Whether two characters match, with or without case.
fn same(a: char, b: char, case: bool) -> bool {
    a == b || (!case && a.to_lowercase().eq(b.to_lowercase()))
}

/// Every match of `query` in `text`, as character ranges; an empty query matches nothing.
pub fn matches(text: &str, query: &str, case: bool) -> Vec<(usize, usize)> {
    let t: Vec<char> = text.chars().collect();
    let q: Vec<char> = query.chars().collect();
    let mut found = Vec::new();
    if q.is_empty() || q.len() > t.len() {
        return found;
    }
    let mut i = 0;
    while i + q.len() <= t.len() {
        if t[i..i + q.len()]
            .iter()
            .zip(&q)
            .all(|(&a, &b)| same(a, b, case))
        {
            found.push((i, i + q.len()));
            i += q.len();
        } else {
            i += 1;
        }
    }
    found
}

/// `text` with each of `ranges` (character ranges, ascending, non-overlapping) replaced by `with`.
pub fn replace(text: &str, ranges: &[(usize, usize)], with: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut next = ranges.iter().peekable();
    let mut skip_to = None;
    for (i, c) in text.chars().enumerate() {
        if skip_to.is_some_and(|end| i < end) {
            continue;
        }
        skip_to = None;
        if let Some(&&(start, end)) = next.peek()
            && start == i
        {
            out.push_str(with);
            next.next();
            if end > start {
                skip_to = Some(end);
                continue;
            }
        }
        out.push(c);
    }
    out
}

/// The match index after `at` (or before it, going back), wrapping; `None` with no matches.
pub fn step(at: usize, count: usize, back: bool) -> Option<usize> {
    match count {
        0 => None,
        n if back => Some((at % n + n - 1) % n),
        n => Some((at + 1) % n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTES: &str = "Record the kick first. The Kick needs a tighter sub.";

    #[test]
    fn matching_honours_case_and_does_not_overlap() {
        assert_eq!(matches(NOTES, "kick", false), vec![(11, 15), (27, 31)]);
        assert_eq!(matches(NOTES, "kick", true), vec![(11, 15)]);
        assert_eq!(matches("aaaa", "aa", true), vec![(0, 2), (2, 4)]);
        assert!(matches(NOTES, "", false).is_empty());
        assert_eq!(matches("Größe GRÖSSE", "größe", false), vec![(0, 5)]);
        assert_eq!(matches("ÉTÉ été", "été", false), vec![(0, 3), (4, 7)]);
    }

    #[test]
    fn replacing_one_or_all_keeps_the_rest() {
        let all = matches(NOTES, "kick", false);
        assert_eq!(
            replace(NOTES, &all, "snare"),
            "Record the snare first. The snare needs a tighter sub."
        );
        assert_eq!(
            replace(NOTES, &all[1..], "bass"),
            "Record the kick first. The bass needs a tighter sub."
        );
        assert_eq!(replace("été", &[(0, 3)], "ete"), "ete");
        assert_eq!(replace("abc", &[], "x"), "abc");
    }

    #[test]
    fn stepping_wraps_both_ways() {
        assert_eq!(step(2, 3, false), Some(0));
        assert_eq!(step(0, 3, true), Some(2));
        assert_eq!(step(5, 3, true), Some(1));
        assert_eq!(step(0, 0, false), None);
    }
}
