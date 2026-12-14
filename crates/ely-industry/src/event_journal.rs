//! 2267 EventJournal: the event journal: a search over it, and each event line coloured by level, following the newest until paused. (compose 0b56c0d9)

use ely_nsh_base::{LogViewerVariant, Size, StackVariant, log_viewer, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EventJournal`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EventJournalProps {
    /// Each event line, newest last.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// A console or bare.
    #[prop(default)]
    pub variant: Prop<EventJournalVariant>,
}

/// The looks of [`EventJournal`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EventJournalVariant {
    /// A console.
    #[default]
    Console,
    /// Bare.
    Bare,
}

/// What a [`EventJournal`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EventJournalEvent {
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// the event journal: a search over it, and each event line coloured by level, following the newest until paused.
#[component]
pub fn EventJournal(props: EventJournalProps, cx: Scope<EventJournalEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::EJ_SEARCH()).placeholder(copy::EJ_HINT()).clear(copy::EJ_CLEAR()).size(Size::Small).on_submit(move |v: &String| cx.emit(EventJournalEvent::Search(v.clone())))
                )
                .child(
                    log_viewer().label(copy::EJ_TITLE()).lines(props.lines).placeholder(copy::EJ_EMPTY()).levels(split(copy::EJ_LEVELS())).follow(copy::EJ_FOLLOW()).paused(copy::EJ_PAUSED())
                        .variant(Prop::bind(move || match props.variant.get() { EventJournalVariant::Console => LogViewerVariant::Console, EventJournalVariant::Bare => LogViewerVariant::Bare }))
                )
        })
    })
}
