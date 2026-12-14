//! 0463 TaxDocumentsList: tax forms for the year picked, how many are ready on a badge and a note while corrected forms may still come. (compose b5d59089)

use ely_nsh_base::{BadgeVariant, CalloutVariant, FileListVariant, Size, StackVariant, badge, callout, file_list, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TaxDocumentsList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TaxDocumentsListProps {
    /// Tax years.
    #[prop(default)]
    pub years: Prop<Vec<SharedString>>,
    /// Form names for the shown year.
    #[prop(default)]
    pub forms: Prop<Vec<SharedString>>,
    /// Sizes, in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// Issue dates.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// The year shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Compact list or table.
    #[prop(default)]
    pub variant: Prop<TaxDocumentsListVariant>,
}

/// The looks of [`TaxDocumentsList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TaxDocumentsListVariant {
    /// A compact list.
    #[default]
    Compact,
    /// A table.
    Table,
}

/// What a [`TaxDocumentsList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TaxDocumentsListEvent {
    /// Another year was shown.
    #[args(index)]
    Year(u32),
    /// A form was opened.
    #[args(index)]
    Open(u32),
}

/// tax forms for the year picked, how many are ready on a badge and a note while corrected forms may still come.
#[component]
pub fn TaxDocumentsList(props: TaxDocumentsListProps, cx: Scope<TaxDocumentsListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::TD_YEAR()).items(props.years).value(props.value).size(Size::Small).on_change(move |i: &u32| cx.emit(TaxDocumentsListEvent::Year(*i)))
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(copy::TD_READY().replace("{n}", &props.forms.with(Vec::len).to_string())))).variant(BadgeVariant::Outline)
                        )
                )
                .child(
                    callout().title(copy::TD_NOTE_TITLE()).body(copy::TD_NOTE()).variant(CalloutVariant::Note)
                )
                .child(
                    file_list().label(copy::TD_TITLE()).files(props.forms).sizes(props.sizes).modified(props.dates).labels(ely_nsh_base::copy::parts_n(copy::TD_LABELS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { TaxDocumentsListVariant::Compact => FileListVariant::Compact, TaxDocumentsListVariant::Table => FileListVariant::Table }))
                        .on_open(move |i: &u32| cx.emit(TaxDocumentsListEvent::Open(*i)))
                )
        })
    })
}
