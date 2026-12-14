//! 0601 QaSection: shoppers' questions narrowed by a search as you type, each with its answer count under it, and a box to ask a new one. (compose bb3b4726)

use ely_nsh_base::{ComposerVariant, HeadingVariant, ListVariant, StackVariant, composer, heading, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QaSection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QaSectionProps {
    /// The questions.
    #[prop(default)]
    pub questions: Prop<Vec<SharedString>>,
    /// How many answers each has.
    #[prop(default)]
    pub answers: Prop<Vec<u32>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<QaSectionVariant>,
}

/// The looks of [`QaSection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QaSectionVariant {
    /// Questions in rows.
    #[default]
    Rows,
    /// Questions numbered.
    Index,
}

/// What a [`QaSection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QaSectionEvent {
    /// A question was opened.
    #[args(index)]
    Open(u32),
    /// A question was asked.
    #[args(question)]
    Ask(String),
}

/// shoppers' questions narrowed by a search as you type, each with its answer count under it, and a box to ask a new one.
#[component]
pub fn QaSection(props: QaSectionProps, cx: Scope<QaSectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let shown = move || { let q = query.get().to_lowercase(); props.questions.get().into_iter().enumerate().filter(|(_, t)| t.to_lowercase().contains(&q)).map(|(i, _)| i).collect::<Vec<_>>() };
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::QA_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    search_field().label(copy::QA_SEARCH()).placeholder(copy::QA_SEARCH_HINT()).clear(copy::QA_CLEAR()).on_change(move |q: &String| query.set(q.clone())).on_clear(move || query.set(String::new()))
                )
                .child(
                    list().label(copy::QA_LIST()).empty(copy::QA_EMPTY())
                        .items(Prop::bind(move || props.questions.with(|q| shown().into_iter().map(|i| q[i].clone()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.answers.with(|a| shown().into_iter().map(|i| SharedString::from(copy::QA_ANSWERS().replace("{n}", &a.get(i).copied().unwrap_or_default().to_string()))).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { QaSectionVariant::Rows => ListVariant::Rows, QaSectionVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(QaSectionEvent::Open(at as u32)) })
                )
                .child(
                    composer().label(copy::QA_ASK()).placeholder(copy::QA_ASK_HINT()).max(300).variant(ComposerVariant::Bar).on_send(move |q: &String| cx.emit(QaSectionEvent::Ask(q.clone())))
                )
        })
    })
}
