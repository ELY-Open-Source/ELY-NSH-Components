//! 1436 SearchByTranscript: finding a moment by its words: a search, and each transcript line that matches with the words marked and its time to jump to. (compose dd463052)

use ely_nsh_base::{ButtonVariant, HighlightVariant, Size, StackVariant, TextVariant, button, highlight, search_field, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SearchByTranscript`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SearchByTranscriptProps {
    /// The transcript lines.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each line's timecode, as shown.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Filled or underlined matches.
    #[prop(default)]
    pub variant: Prop<SearchByTranscriptVariant>,
}

/// The looks of [`SearchByTranscript`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SearchByTranscriptVariant {
    /// Filled matches.
    #[default]
    Fill,
    /// Underlined matches.
    Underline,
}

/// What a [`SearchByTranscript`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SearchByTranscriptEvent {
    /// The search changed.
    #[args(query)]
    Search(String),
    /// A line's time was pressed.
    #[args(line)]
    Jump(u32),
}

/// finding a moment by its words: a search, and each transcript line that matches with the words marked and its time to jump to.
#[component]
pub fn SearchByTranscript(props: SearchByTranscriptProps, cx: Scope<SearchByTranscriptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let look = move || match props.variant.get() { SearchByTranscriptVariant::Fill => HighlightVariant::Fill, SearchByTranscriptVariant::Underline => HighlightVariant::Underline };
            let rows = dynamic(move || { let q = query.get().to_lowercase(); stack().variant(StackVariant::Column).children(props.lines.get().into_iter().enumerate().filter(|(_, l)| q.is_empty() || l.to_lowercase().contains(&q)).map(move |(i, l)| { let at = i as u32;
              stack().variant(StackVariant::Row)
                .child(button().label(props.times.with(|t| t.get(i).cloned().unwrap_or_default())).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(SearchByTranscriptEvent::Jump(at))))
                .child(highlight().text(l).query(Prop::bind(move || query.get())).variant(Prop::bind(look)))
                .into_element() }).collect::<Vec<_>>()) });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::ST_SEARCH()).placeholder(copy::ST_PLACEHOLDER()).clear(copy::ST_CLEAR()).size(Size::Small).on_change(move |q: &String| { query.set(q.clone().into()); cx.emit(SearchByTranscriptEvent::Search(q.clone())) })
                )
                .child(
                    rows
                )
                .child(
                    text().variant(TextVariant::Muted).text(copy::ST_NOTE())
                )
        })
    })
}
