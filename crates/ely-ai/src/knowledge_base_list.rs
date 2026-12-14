//! 2569 KnowledgeBaseList: the knowledge bases: totals of bases, documents and chunks, each base with its documents and last update, and a key to make a new one. (compose 56501100)

use ely_nsh_base::{ButtonVariant, KpiStripVariant, ListVariant, Size, StackVariant, button, kpi_strip, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`KnowledgeBaseList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct KnowledgeBaseListProps {
    /// Each base.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each base's documents and last update.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Bases, documents and chunks.
    #[prop(default)]
    pub totals: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<KnowledgeBaseListVariant>,
}

/// The looks of [`KnowledgeBaseList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum KnowledgeBaseListVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`KnowledgeBaseList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum KnowledgeBaseListEvent {
    /// A base was opened.
    #[args(base)]
    Open(u32),
    /// New was pressed.
    New,
}

/// the knowledge bases: totals of bases, documents and chunks, each base with its documents and last update, and a key to make a new one.
#[component]
pub fn KnowledgeBaseList(props: KnowledgeBaseListProps, cx: Scope<KnowledgeBaseListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::KB_TOTALS()).items(split(copy::KB_TERMS())).values(props.totals).variant(KpiStripVariant::Strip)
                )
                .child(
                    list().label(copy::KB_TITLE()).items(props.names).descriptions(props.notes).empty(copy::KB_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { KnowledgeBaseListVariant::Rows => ListVariant::Rows, KnowledgeBaseListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(KnowledgeBaseListEvent::Open(*i)))
                )
                .child(
                    button().label(copy::KB_NEW()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(KnowledgeBaseListEvent::New))
                )
        })
    })
}
