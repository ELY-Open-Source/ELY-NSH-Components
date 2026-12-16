//! 2536 ConversationSidebar: the list of past conversations: a key for a new one, a search, and the conversations under today, yesterday and earlier. (compose 20975926)

use ely_nsh_base::{ButtonVariant, SearchFieldVariant, Size, StackVariant, StickyHeaderVariant, button, search_field, stack, sticky_header};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConversationSidebar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConversationSidebarProps {
    /// Each conversation's title, newest first.
    #[prop(default)]
    pub rows: Prop<Vec<SharedString>>,
    /// How many fall under today, yesterday and earlier.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// Bands or rules.
    #[prop(default)]
    pub variant: Prop<ConversationSidebarVariant>,
}

/// The looks of [`ConversationSidebar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConversationSidebarVariant {
    /// Bands.
    #[default]
    Band,
    /// Rules.
    Rule,
}

/// What a [`ConversationSidebar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConversationSidebarEvent {
    /// New was pressed.
    New,
    /// A conversation was opened.
    #[args(conversation)]
    Open(u32),
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// the list of past conversations: a key for a new one, a search, and the conversations under today, yesterday and earlier.
#[component]
pub fn ConversationSidebar(props: ConversationSidebarProps, cx: Scope<ConversationSidebarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    button().label(copy::CS_NEW()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ConversationSidebarEvent::New))
                )
                .child(
                    search_field().label(copy::CS_SEARCH()).placeholder(copy::CS_HINT()).clear(copy::CS_CLEAR()).variant(SearchFieldVariant::Quiet).size(Size::Small)
                        .on_submit(move |q: &String| cx.emit(ConversationSidebarEvent::Search(q.clone())))
                )
                .child(
                    sticky_header().label(copy::CS_LIST()).sections(split(copy::CS_SECTIONS())).counts(props.counts).rows(props.rows)
                        .variant(Prop::bind(move || match props.variant.get() { ConversationSidebarVariant::Band => StickyHeaderVariant::Band, ConversationSidebarVariant::Rule => StickyHeaderVariant::Rule }))
                        .on_select(move |i: &u32| cx.emit(ConversationSidebarEvent::Open(*i)))
                )
        })
    })
}
