//! 1432 SmartCollections: collections that fill themselves: the saved ones with their clip count, and the rules of the one open. (compose dd463052)

use ely_nsh_base::{ListVariant, Size, StackVariant, list, query_builder, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SmartCollections`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SmartCollectionsProps {
    /// The saved collections.
    #[prop(default)]
    pub collections: Prop<Vec<SharedString>>,
    /// A line under each, its clip count.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The clip fields a rule can test.
    #[prop(default)]
    pub fields: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<SmartCollectionsVariant>,
}

/// The looks of [`SmartCollections`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SmartCollectionsVariant {
    /// Rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`SmartCollections`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SmartCollectionsEvent {
    /// A collection was opened.
    #[args(collection)]
    Open(u32),
    /// The rules changed.
    #[args(query)]
    Rules(String),
}

/// collections that fill themselves: the saved ones with their clip count, and the rules of the one open.
#[component]
pub fn SmartCollections(props: SmartCollectionsProps, cx: Scope<SmartCollectionsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::SC_LIST()).items(props.collections).descriptions(props.counts).empty(copy::SC_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SmartCollectionsVariant::Rows => ListVariant::Rows, SmartCollectionsVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(SmartCollectionsEvent::Open(*i)))
                )
                .child(
                    query_builder().title(copy::SC_RULES()).fields(props.fields).operators(split(copy::SC_OPERATORS())).placeholder(copy::SC_VALUE()).combinators(split(copy::SC_JOINS())).add(copy::SC_ADD()).remove(copy::SC_REMOVE()).preview(copy::SC_PREVIEW())
                        .on_change(move |q: &String| cx.emit(SmartCollectionsEvent::Rules(q.clone())))
                )
        })
    })
}
