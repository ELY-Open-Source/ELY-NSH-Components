//! Mentions and commands: a trigger such as `@` or `/` at the start or after a space opens a query that runs to the text's end.

use nsh_core::prelude::SharedString;

/// Suggestions shown at once.
pub const SHOWN: usize = 6;

/// The open query: the byte where its `trigger` sits and the text typed after it.
pub fn pending(text: &str, trigger: char) -> Option<(usize, &str)> {
    let at = text.rfind(trigger)?;
    let query = &text[at + trigger.len_utf8()..];
    let opens = text[..at]
        .chars()
        .next_back()
        .is_none_or(char::is_whitespace);
    (opens && !query.chars().any(char::is_whitespace)).then_some((at, query))
}

/// The options whose name holds `query`, without case; names starting with it first.
pub fn matches(options: &[SharedString], query: &str) -> Vec<SharedString> {
    let q = query.to_lowercase();
    let (mut first, mut rest): (Vec<_>, Vec<_>) = options
        .iter()
        .filter(|o| o.to_lowercase().contains(&q))
        .cloned()
        .partition(|o| o.to_lowercase().starts_with(&q));
    first.append(&mut rest);
    first.truncate(SHOWN);
    first
}

/// The text with its open query replaced by the trigger, `name` and a space.
pub fn complete(text: &str, trigger: char, name: &str) -> String {
    match pending(text, trigger) {
        Some((at, _)) => format!("{}{trigger}{name} ", &text[..at]),
        None => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_opens_only_at_a_word_start_and_ends_at_a_space() {
        assert_eq!(pending("@", '@'), Some((0, "")));
        assert_eq!(pending("ping @ma", '@'), Some((5, "ma")));
        assert_eq!(pending("mail a@b", '@'), None);
        assert_eq!(pending("@mara done", '@'), None);
        assert_eq!(pending("no mention", '@'), None);
        assert_eq!(pending("go /exp", '/'), Some((3, "exp")));
        assert_eq!(pending("a/b", '/'), None);
    }

    #[test]
    fn matches_put_prefixes_first_and_cap_the_list() {
        let o: Vec<SharedString> = ["Lena", "Mara", "Omar", "Marek"].map(Into::into).to_vec();
        assert_eq!(matches(&o, "ma"), vec!["Mara", "Marek", "Omar"]);
        let many: Vec<SharedString> = (0..10).map(|i| format!("a{i}").into()).collect();
        assert_eq!(matches(&many, "a").len(), SHOWN);
    }

    #[test]
    fn completing_replaces_the_query() {
        assert_eq!(complete("ping @ma", '@', "Mara"), "ping @Mara ");
        assert_eq!(complete("plain", '@', "Mara"), "plain");
        assert_eq!(complete("/bo", '/', "bounce"), "/bounce ");
    }
}
