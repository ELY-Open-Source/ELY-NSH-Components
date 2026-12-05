//! Highlight: running text with every match of a query marked in the accent.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::tokens::{
    FONT_SANS, LEADING_BODY, LEADING_CAPTION, LEADING_TITLE, Size, TEXT_BODY, TEXT_CAPTION,
    TEXT_TITLE, WEIGHT_BODY, WEIGHT_LABEL,
};

/// The props of [`Highlight`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HighlightProps {
    /// The words.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// What to mark; matched without regard to case. Empty marks nothing.
    #[prop(default)]
    pub query: Prop<SharedString>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// A run of the text: where it starts, its words, and whether it matches.
#[derive(Debug, Clone, PartialEq)]
struct Run {
    start: usize,
    words: SharedString,
    hit: bool,
}

/// Whether `a` and `b` are the same character regardless of case.
fn same(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// The text cut into alternating plain and matching runs; matches do not overlap.
fn runs(text: &str, query: &str) -> Vec<Run> {
    let needle: Vec<char> = query.chars().collect();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out = Vec::new();
    let (mut plain, mut i) = (0, 0);
    let mut push = |start: usize, end: usize, hit: bool| {
        if end > start {
            out.push(Run {
                start,
                words: SharedString::from(text[start..end].to_owned()),
                hit,
            });
        }
    };
    while !needle.is_empty() && i + needle.len() <= chars.len() {
        if chars[i..i + needle.len()]
            .iter()
            .zip(&needle)
            .all(|((_, a), b)| same(*a, *b))
        {
            let start = chars[i].0;
            let end = chars.get(i + needle.len()).map_or(text.len(), |c| c.0);
            push(plain, start, false);
            push(start, end, true);
            plain = end;
            i += needle.len();
        } else {
            i += 1;
        }
    }
    push(plain, text.len(), false);
    out
}

/// Type size and leading at a size.
fn metrics(size: Size) -> (Points, Points) {
    match size {
        Size::Small => (TEXT_CAPTION, LEADING_CAPTION),
        Size::Default => (TEXT_BODY, LEADING_BODY),
        Size::Large => (TEXT_TITLE, LEADING_TITLE),
    }
}

/// Body text whose matches take the accent and a heavier weight; screen readers read the text whole.
#[component]
pub fn Highlight(props: HighlightProps) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    // A run's key holds whether it matches, so that never changes for a run.
    let run = move |r: ReadSignal<Run>, _: ReadSignal<usize>| {
        let hit = r.get_untracked().hit;
        text(move || r.get().words)
            .font_weight(if hit { WEIGHT_LABEL } else { WEIGHT_BODY })
            .text_color(move || {
                if hit {
                    theme().primary
                } else {
                    theme().muted_foreground
                }
            })
    };
    text("")
        .font_family(FONT_SANS.family)
        .text_size(move || metric().0)
        .line_height(move || metric().1)
        .label(props.text)
        .child(each(
            move || runs(&props.text.get(), &props.query.get()),
            |r| (r.start, r.hit),
            run,
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(text: &str, query: &str) -> Vec<(String, bool)> {
        runs(text, query)
            .into_iter()
            .map(|r| (r.words.to_string(), r.hit))
            .collect()
    }

    #[test]
    fn every_match_is_marked_regardless_of_case() {
        assert_eq!(
            marked("Kick under the kick", "KICK"),
            [
                ("Kick".into(), true),
                (" under the ".into(), false),
                ("kick".into(), true)
            ]
        );
    }

    #[test]
    fn an_empty_query_or_no_match_leaves_the_text_plain() {
        assert_eq!(marked("Bass", ""), [("Bass".into(), false)]);
        assert_eq!(marked("Bass", "lead"), [("Bass".into(), false)]);
        assert!(marked("", "a").is_empty());
    }

    #[test]
    fn matches_do_not_overlap_and_multibyte_text_cuts_on_characters() {
        assert_eq!(
            marked("aaa", "aa"),
            [("aa".into(), true), ("a".into(), false)]
        );
        assert_eq!(
            marked("Ébène", "ÈNE"),
            [("Éb".into(), false), ("ène".into(), true)]
        );
    }
}
