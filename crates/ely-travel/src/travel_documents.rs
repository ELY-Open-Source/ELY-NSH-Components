//! 1828 TravelDocuments: the trip's papers: passports, visas and tickets as files with their size and date, a warning when one runs out soon, and a key to add one. (compose f117ead0)

use ely_nsh_base::{AlertVariant, ButtonVariant, FileListVariant, SpacerVariant, StackVariant, alert, button, file_list, spacer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TravelDocuments`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TravelDocumentsProps {
    /// The documents.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each one's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// When each was added, as written.
    #[prop(default)]
    pub modified: Prop<Vec<SharedString>>,
    /// The expiry warning; empty shows none.
    #[prop(default)]
    pub warning: Prop<SharedString>,
    /// A table or compact rows.
    #[prop(default)]
    pub variant: Prop<TravelDocumentsVariant>,
}

/// The looks of [`TravelDocuments`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TravelDocumentsVariant {
    /// A table.
    #[default]
    Table,
    /// Compact rows.
    Compact,
}

/// What a [`TravelDocuments`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TravelDocumentsEvent {
    /// A document was opened.
    #[args(file)]
    Open(u32),
    /// A document was removed.
    #[args(file)]
    Remove(u32),
    /// Add was pressed.
    Add,
}

/// the trip's papers: passports, visas and tickets as files with their size and date, a warning when one runs out soon, and a key to add one.
#[component]
pub fn TravelDocuments(props: TravelDocumentsProps, cx: Scope<TravelDocumentsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let warn = dynamic(move || if props.warning.with(|w| w.is_empty()) { spacer().variant(SpacerVariant::Blank).into_element() } else { alert().title(copy::TO_EXPIRES()).body(props.warning).variant(AlertVariant::Warning).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    warn
                )
                .child(
                    file_list().label(copy::TO_LABEL()).files(props.files).sizes(props.sizes).modified(props.modified).labels(ely_nsh_base::copy::parts_n(copy::TO_WORDS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { TravelDocumentsVariant::Table => FileListVariant::Table, TravelDocumentsVariant::Compact => FileListVariant::Compact }))
                        .on_open(move |i: &u32| cx.emit(TravelDocumentsEvent::Open(*i))).on_remove(move |i: &u32| cx.emit(TravelDocumentsEvent::Remove(*i)))
                )
                .child(
                    button().label(copy::TO_ADD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(TravelDocumentsEvent::Add))
                )
        })
    })
}
