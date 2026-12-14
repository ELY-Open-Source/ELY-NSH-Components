//! 2068 ArchiveSearch: searching past coverage: a query, a date span, filters by section and kind, the hits with date and section, and how many were found. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, ChipSelectVariant, DatePickerVariant, ListVariant, SearchFieldVariant, Size, StackVariant, caption, chip_select, date_picker, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ArchiveSearch`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ArchiveSearchProps {
    /// The stories found.
    #[prop(default)]
    pub hits: Prop<Vec<SharedString>>,
    /// Each hit's date and section.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<ArchiveSearchVariant>,
}

/// The looks of [`ArchiveSearch`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ArchiveSearchVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`ArchiveSearch`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ArchiveSearchEvent {
    /// A search was sent.
    #[args(query, span)]
    Search(String, String),
    /// A hit was opened.
    #[args(hit)]
    Open(u32),
}

/// searching past coverage: a query, a date span, filters by section and kind, the hits with date and section, and how many were found.
#[component]
pub fn ArchiveSearch(props: ArchiveSearchProps, cx: Scope<ArchiveSearchEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal(SharedString::default());
            let filters = signal(Vec::<SharedString>::new());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::AS_SEARCH()).placeholder(copy::AS_SEARCH_HINT()).clear(copy::AS_CLEAR()).variant(SearchFieldVariant::Outline)
                        .on_submit(move |q: &String| cx.emit(ArchiveSearchEvent::Search(q.clone(), span.get_untracked().to_string())))
                )
                .child(
                    date_picker().label(copy::AS_SPAN()).value(Prop::bind(move || span.get())).keys(split(copy::AS_KEYS())).weekdays(split(copy::AS_WEEKDAYS())).months(split(copy::AS_MONTHS())).variant(DatePickerVariant::Range).size(Size::Small)
                        .on_change(move |v: &String| span.set(v.clone().into()))
                )
                .child(
                    chip_select().label(copy::AS_FILTERS()).items(split(copy::AS_FILTER_NAMES())).value(Prop::bind(move || filters.get())).variant(ChipSelectVariant::Outline).size(Size::Small)
                        .on_change(move |v: &Vec<String>| filters.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::AS_FOUND().replace("{n}", &props.hits.with(|h| h.len()).to_string()))))
                )
                .child(
                    list().label(copy::AS_RESULTS()).items(props.hits).descriptions(props.notes).empty(copy::AS_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ArchiveSearchVariant::Rows => ListVariant::Rows, ArchiveSearchVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(ArchiveSearchEvent::Open(*i)))
                )
        })
    })
}
