//! 0427 FilingsList: regulatory filings as documents with size and date, the form types filtered on chips; a press opens one. (compose b5d59089)

use ely_nsh_base::{FileListVariant, Size, StackVariant, chip_select, file_list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FilingsList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FilingsListProps {
    /// Form and title per filing.
    #[prop(default)]
    pub filings: Prop<Vec<SharedString>>,
    /// Size per filing, in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// Filed date per filing.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Table or compact list.
    #[prop(default)]
    pub variant: Prop<FilingsListVariant>,
}

/// The looks of [`FilingsList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FilingsListVariant {
    /// A table.
    #[default]
    Table,
    /// A compact list.
    Compact,
}

/// What a [`FilingsList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilingsListEvent {
    /// A filing was opened.
    #[args(index)]
    Open(u32),
    /// The form filter changed.
    #[args(forms)]
    Forms(Vec<String>),
}

/// regulatory filings as documents with size and date, the form types filtered on chips; a press opens one.
#[component]
pub fn FilingsList(props: FilingsListProps, cx: Scope<FilingsListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::FL_FORMS()).items(split(copy::FL_FORM_TYPES())).size(Size::Small).on_change(move |f: &Vec<String>| cx.emit(FilingsListEvent::Forms(f.clone())))
                )
                .child(
                    file_list().label(copy::FL_TITLE()).files(props.filings).sizes(props.sizes).modified(props.dates).labels(ely_nsh_base::copy::parts_n(copy::FL_LABELS(), 6).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { FilingsListVariant::Table => FileListVariant::Table, FilingsListVariant::Compact => FileListVariant::Compact }))
                        .on_open(move |i: &u32| cx.emit(FilingsListEvent::Open(*i)))
                )
        })
    })
}
