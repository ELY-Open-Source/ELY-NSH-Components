//! 2532 CitationChips: an answer with its sources: the text, then a numbered chip for each source that opens a card with its title, site and the quoted passage. (compose 56501100)

use ely_nsh_base::{HoverCardVariant, StackVariant, TextVariant, hover_card, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CitationChips`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CitationChipsProps {
    /// The answer.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// Each source's title.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each source's site.
    #[prop(default)]
    pub domains: Prop<Vec<SharedString>>,
    /// The passage quoted from each.
    #[prop(default)]
    pub snippets: Prop<Vec<SharedString>>,
    /// A card or compact.
    #[prop(default)]
    pub variant: Prop<CitationChipsVariant>,
}

/// The looks of [`CitationChips`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CitationChipsVariant {
    /// A card.
    #[default]
    Card,
    /// Compact.
    Compact,
}

/// What a [`CitationChips`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CitationChipsEvent {
    /// A source was opened.
    #[args(source)]
    Open(u32),
}

/// an answer with its sources: the text, then a numbered chip for each source that opens a card with its title, site and the quoted passage.
#[component]
pub fn CitationChips(props: CitationChipsProps, cx: Scope<CitationChipsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = move |v: Prop<Vec<SharedString>>, i: usize| v.with(|l| l.get(i).cloned().unwrap_or_default());
            let chips = dynamic(move || stack().variant(StackVariant::Row).children(props.titles.get().into_iter().enumerate().map(move |(i, t)|
              hover_card().title(t).subtitle(at(props.domains, i)).body(at(props.snippets, i))
                .trigger(SharedString::from(copy::CC_MARK().replace("{n}", &(i + 1).to_string()).replace("{site}", &at(props.domains, i))))
                .variant(match props.variant.get() { CitationChipsVariant::Card => HoverCardVariant::Card, CitationChipsVariant::Compact => HoverCardVariant::Compact })
                .on_press(move || cx.emit(CitationChipsEvent::Open(i as u32))).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    text().text(props.text).variant(TextVariant::Body)
                )
                .child(
                    chips
                )
        })
    })
}
