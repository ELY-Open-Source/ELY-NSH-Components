//! 2063 TopContentTable: the most-read stories over a span: rank, title, readers, time read and share of traffic, with a span switch and a sort. (compose 91068e5b)

use ely_nsh_base::{DataTableVariant, SegmentedControlVariant, Size, SortMenuEvent, StackVariant, data_table, segmented_control, sort_menu, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TopContentTable`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TopContentTableProps {
    /// The stories: title, readers, minutes read, share.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Outline or striped.
    #[prop(default)]
    pub variant: Prop<TopContentTableVariant>,
}

/// The looks of [`TopContentTable`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TopContentTableVariant {
    /// Outline.
    #[default]
    Outline,
    /// Striped.
    Striped,
}

/// What a [`TopContentTable`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TopContentTableEvent {
    /// The span changed.
    #[args(span)]
    Span(u32),
    /// The sort changed.
    #[args(column, descending)]
    Sort(u32, bool),
    /// A story was opened.
    #[args(story)]
    Open(u32),
}

/// the most-read stories over a span: rank, title, readers, time read and share of traffic, with a span switch and a sort.
#[component]
pub fn TopContentTable(props: TopContentTableProps, cx: Scope<TopContentTableEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::TC_SPAN()).items(split(copy::TC_SPANS())).value(Prop::bind(move || span.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                                .on_change(move |i: &u32| { span.set(*i); cx.emit(TopContentTableEvent::Span(*i)) })
                        )
                        .child(
                            sort_menu().label(copy::TC_SORT()).keys(split(copy::TC_KEYS())).ascending(copy::TC_UP()).descending(copy::TC_DOWN()).trigger(copy::TC_TRIGGER())
                                .on_change(move |e: &SortMenuEvent| { let SortMenuEvent::Change(k, d) = e; cx.emit(TopContentTableEvent::Sort(*k, *d)) })
                        )
                )
                .child(
                    data_table().label(copy::TC_LABEL()).columns(split(copy::TC_COLUMNS())).empty(copy::TC_EMPTY()).sort(copy::TC_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.rows.with(|r| r.iter().enumerate().map(|(i, row)| { let mut out = vec![SharedString::from(format!("{:02}", i + 1))]; out.extend(row.iter().cloned()); out }).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { TopContentTableVariant::Outline => DataTableVariant::Outline, TopContentTableVariant::Striped => DataTableVariant::Striped }))
                        .on_select(move |i: &u32| cx.emit(TopContentTableEvent::Open(*i)))
                )
        })
    })
}
