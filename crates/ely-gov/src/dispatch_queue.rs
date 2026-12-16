//! 2490 DispatchQueue: the calls waiting for a unit: how many wait, the order to sort them in, and each call with priority, type, address and wait, to take. (compose 5fb7f096)

use ely_nsh_base::{DataTableVariant, IndicatorVariant, Size, SortDirection, SortMenuEvent, SortMenuVariant, StackVariant, data_table, indicator, sort_menu, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DispatchQueue`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DispatchQueueProps {
    /// Each call: priority, type, address, wait.
    #[prop(default)]
    pub calls: Prop<Vec<Vec<SharedString>>>,
    /// A field or bare sort key.
    #[prop(default)]
    pub variant: Prop<DispatchQueueVariant>,
}

/// The looks of [`DispatchQueue`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DispatchQueueVariant {
    /// A field.
    #[default]
    Field,
    /// Bare.
    Bare,
}

/// What a [`DispatchQueue`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DispatchQueueEvent {
    /// A call was taken.
    #[args(call)]
    Take(u32),
}

/// the calls waiting for a unit: how many wait, the order to sort them in, and each call with priority, type, address and wait, to take.
#[component]
pub fn DispatchQueue(props: DispatchQueueProps, cx: Scope<DispatchQueueEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let key = signal(0u32);
            let order = signal(SortDirection::Ascending);
            let sorted = move || { let k = key.get() as usize; let mut idx: Vec<usize> = props.calls.with(|c| (0..c.len()).collect()); props.calls.with(|c| idx.sort_by(|a, b| c[*a].get(k).map(|s| s.as_str()).cmp(&c[*b].get(k).map(|s| s.as_str())))); if order.get() == SortDirection::Descending { idx.reverse(); } idx };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            indicator().label(copy::DQ_WAITING()).count(Prop::bind(move || props.calls.with(|c| c.len() as u32))).max(99).announce(copy::DQ_WAITING_SAY()).variant(IndicatorVariant::Count).size(Size::Small)
                        )
                        .child(
                            sort_menu().label(copy::DQ_SORT()).keys(split(copy::DQ_KEYS())).value(Prop::bind(move || key.get())).direction(Prop::bind(move || order.get())).ascending(copy::DQ_UP()).descending(copy::DQ_DOWN()).trigger(copy::DQ_TRIGGER())
                                .variant(Prop::bind(move || match props.variant.get() { DispatchQueueVariant::Field => SortMenuVariant::Field, DispatchQueueVariant::Bare => SortMenuVariant::Bare }))
                                .on_change(move |e: &SortMenuEvent| { let SortMenuEvent::Change(k, d) = e; key.set(*k); order.set(if *d { SortDirection::Descending } else { SortDirection::Ascending }) })
                        )
                )
                .child(
                    data_table().label(copy::DQ_TABLE()).columns(split(copy::DQ_COLUMNS())).rows(Prop::bind(move || sorted().into_iter().map(|i| props.calls.with(|c| c[i].clone())).collect::<Vec<_>>())).empty(copy::DQ_NONE()).sort(copy::DQ_COLUMN_SORT()).variant(DataTableVariant::Striped)
                        .on_select(move |i: &u32| if let Some(n) = sorted().get(*i as usize) { cx.emit(DispatchQueueEvent::Take(*n as u32)) })
                )
        })
    })
}
