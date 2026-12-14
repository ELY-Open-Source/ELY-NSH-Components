//! 2371 CounterpartyList: trading counterparties: a field to find one, and each with its rating, credit limit and exposure, to open. (compose df1b3680)

use ely_nsh_base::{DataTableVariant, SearchFieldVariant, StackVariant, data_table, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CounterpartyList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CounterpartyListProps {
    /// Each counterparty.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's rating, credit limit and exposure.
    #[prop(default)]
    pub details: Prop<Vec<Vec<SharedString>>>,
    /// Outline or quiet search.
    #[prop(default)]
    pub variant: Prop<CounterpartyListVariant>,
}

/// The looks of [`CounterpartyList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CounterpartyListVariant {
    /// An outline field.
    #[default]
    Outline,
    /// A quiet field.
    Quiet,
}

/// What a [`CounterpartyList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CounterpartyListEvent {
    /// A counterparty was opened.
    #[args(counterparty)]
    Open(u32),
}

/// trading counterparties: a field to find one, and each with its rating, credit limit and exposure, to open.
#[component]
pub fn CounterpartyList(props: CounterpartyListProps, cx: Scope<CounterpartyListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(String::new());
            let shown = move || props.names.with(|n| n.iter().enumerate().filter(|(_, x)| query.with(|q| x.to_lowercase().contains(&q.to_lowercase()))).map(|(i, _)| i).collect::<Vec<_>>());
            let rows = move || shown().into_iter().map(|i| { let mut r = vec![props.names.with(|n| n[i].clone())]; r.extend(props.details.with(|d| d.get(i).cloned().unwrap_or_default())); r }).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::CY_FIND()).value(Prop::bind(move || SharedString::from(query.get()))).placeholder(copy::CY_PLACEHOLDER()).clear(copy::CY_CLEAR())
                        .variant(Prop::bind(move || match props.variant.get() { CounterpartyListVariant::Outline => SearchFieldVariant::Outline, CounterpartyListVariant::Quiet => SearchFieldVariant::Quiet }))
                        .on_change(move |q: &String| query.set(q.clone()))
                )
                .child(
                    data_table().label(copy::CY_TITLE()).columns(split(copy::CY_COLUMNS())).rows(Prop::bind(rows)).empty(copy::CY_EMPTY()).sort(copy::CY_SORT()).variant(DataTableVariant::Striped)
                        .on_select(move |i: &u32| if let Some(n) = shown().get(*i as usize) { cx.emit(CounterpartyListEvent::Open(*n as u32)) })
                )
        })
    })
}
