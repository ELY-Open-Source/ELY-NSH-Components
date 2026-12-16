//! 2261 AlarmList: the alarm list: chips to filter by priority, each alarm's time, tag, message, priority and state in a table, and the active and unacknowledged counts below. (compose 247baaca)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, StatusBarVariant, chip_select, data_table, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlarmList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlarmListProps {
    /// Each alarm: time, tag, message, priority, state.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Active and unacknowledged counts.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<AlarmListVariant>,
}

/// The looks of [`AlarmList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlarmListVariant {
    /// An outline table.
    #[default]
    Outline,
    /// A striped table.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`AlarmList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlarmListEvent {
    /// An alarm was opened.
    #[args(alarm)]
    Open(u32),
    /// The filter changed.
    #[args(priorities)]
    Filter(Vec<String>),
}

/// the alarm list: chips to filter by priority, each alarm's time, tag, message, priority and state in a table, and the active and unacknowledged counts below.
#[component]
pub fn AlarmList(props: AlarmListProps, cx: Scope<AlarmListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::AL_FILTER()).items(split(copy::AL_PRIORITIES())).size(Size::Small).on_change(move |v: &Vec<String>| cx.emit(AlarmListEvent::Filter(v.clone())))
                )
                .child(
                    data_table().label(copy::AL_TITLE()).columns(split(copy::AL_COLUMNS())).rows(props.rows).empty(copy::AL_EMPTY()).sort(copy::AL_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AlarmListVariant::Outline => DataTableVariant::Outline, AlarmListVariant::Striped => DataTableVariant::Striped, AlarmListVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(AlarmListEvent::Open(*i)))
                )
                .child(
                    status_bar().label(copy::AL_COUNTS()).items(split(copy::AL_COUNT_NAMES())).values(props.counts).variant(StatusBarVariant::Bar)
                )
        })
    })
}
