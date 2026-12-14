//! 2065 TaxonomyManager: the site's sections and topics as an outline: each with its story count, a field to add a topic, and the topic chosen with keys to rename or merge it. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, TreeTableVariant, button, stack, text_field, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaxonomyManager`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaxonomyManagerProps {
    /// The sections and topics in outline order.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Each one's depth.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Each one's story count.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<TaxonomyManagerVariant>,
}

/// The looks of [`TaxonomyManager`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaxonomyManagerVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`TaxonomyManager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TaxonomyManagerEvent {
    /// A term was chosen.
    #[args(term)]
    Select(u32),
    /// A topic was added.
    #[args(term)]
    Add(String),
    /// A merge was asked for.
    #[args(term)]
    Merge(u32),
}

/// the site's sections and topics as an outline: each with its story count, a field to add a topic, and the topic chosen with keys to rename or merge it.
#[component]
pub fn TaxonomyManager(props: TaxonomyManagerProps, cx: Scope<TaxonomyManagerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(None::<u32>);
            let draft = signal(SharedString::default());
            stack().variant(StackVariant::Column)
                .child(
                    tree_table().label(copy::TX_LABEL()).columns(split(copy::TX_COLUMNS())).depths(props.depths)
                        .rows(Prop::bind(move || props.terms.with(|t| t.iter().enumerate().map(|(i, n)| vec![n.clone(), SharedString::from(props.counts.with(|c| c.get(i).copied().unwrap_or(0)).to_string())]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { TaxonomyManagerVariant::Table => TreeTableVariant::Table, TaxonomyManagerVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| { picked.set(Some(*i)); cx.emit(TaxonomyManagerEvent::Select(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::TX_NEW()).placeholder(copy::TX_NEW_HINT()).value(Prop::bind(move || draft.get())).size(Size::Small)
                                .on_change(move |v: &String| draft.set(v.clone().into()))
                        )
                        .child(
                            button().label(copy::TX_ADD()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || draft.get().is_empty()))
                                .on_press(move || { cx.emit(TaxonomyManagerEvent::Add(draft.get_untracked().to_string())); draft.set(SharedString::default()) })
                        )
                )
                .child(
                    button().label(copy::TX_MERGE()).variant(ButtonVariant::Quiet).size(Size::Small).disabled(Prop::bind(move || picked.get().is_none()))
                        .on_press(move || if let Some(i) = picked.get_untracked() { cx.emit(TaxonomyManagerEvent::Merge(i)) })
                )
        })
    })
}
