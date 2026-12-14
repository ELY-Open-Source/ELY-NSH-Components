//! 0462 StatementDownloadList: monthly statements for the month picked, each a file to open or download. (compose b5d59089)

use ely_nsh_base::{FileListVariant, MonthPickerVariant, StackVariant, file_list, month_picker, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StatementDownloadList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StatementDownloadListProps {
    /// The month shown, `YYYY-MM`.
    #[prop(default)]
    pub month: Prop<SharedString>,
    /// Statement names.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Sizes, in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// Issue dates.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Table or compact list.
    #[prop(default)]
    pub variant: Prop<StatementDownloadListVariant>,
}

/// The looks of [`StatementDownloadList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StatementDownloadListVariant {
    /// A table.
    #[default]
    Table,
    /// A compact list.
    Compact,
}

/// What a [`StatementDownloadList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StatementDownloadListEvent {
    /// Another month was picked.
    #[args(month)]
    Month(String),
    /// A statement was opened.
    #[args(index)]
    Open(u32),
}

/// monthly statements for the month picked, each a file to open or download.
#[component]
pub fn StatementDownloadList(props: StatementDownloadListProps, cx: Scope<StatementDownloadListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    month_picker().label(copy::SD_MONTH()).value(props.month).months(split(copy::SD_MONTHS())).controls(split(copy::SD_CONTROLS())).variant(MonthPickerVariant::Month)
                        .on_change(move |m: &String| cx.emit(StatementDownloadListEvent::Month(m.clone())))
                )
                .child(
                    file_list().label(copy::SD_TITLE()).files(props.files).sizes(props.sizes).modified(props.dates).labels(ely_nsh_base::copy::parts_n(copy::SD_LABELS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { StatementDownloadListVariant::Table => FileListVariant::Table, StatementDownloadListVariant::Compact => FileListVariant::Compact }))
                        .on_open(move |i: &u32| cx.emit(StatementDownloadListEvent::Open(*i)))
                )
        })
    })
}
