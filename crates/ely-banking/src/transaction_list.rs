//! 0477 TransactionList: transactions under sticky day headers, narrowed by a search on the merchant as it is typed. (compose 4b766c6f)

use ely_nsh_base::{StackVariant, StickyHeaderVariant, search_field, stack, sticky_header};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransactionList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransactionListProps {
    /// Day, merchant and amount per transaction, newest first.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Banded or ruled day headers.
    #[prop(default)]
    pub variant: Prop<TransactionListVariant>,
}

/// The looks of [`TransactionList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransactionListVariant {
    /// Day headers on a band.
    #[default]
    Band,
    /// Day headers on a rule.
    Rule,
}

/// What a [`TransactionList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransactionListEvent {
    /// A transaction was opened, by its index among all rows.
    #[args(index)]
    Select(u32),
}

/// transactions under sticky day headers, narrowed by a search on the merchant as it is typed.
#[component]
pub fn TransactionList(props: TransactionListProps, cx: Scope<TransactionListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let kept = move || props.rows.with(|r| r.iter().enumerate()
                .filter(|(_, row)| query.with(|q| q.is_empty() || row.get(1).is_some_and(|m| m.to_lowercase().contains(&q.to_lowercase()))))
                .map(|(i, _)| i).collect::<Vec<_>>());
            let grouped = move || props.rows.with(|r| {
                let mut days: Vec<SharedString> = Vec::new();
                let mut counts: Vec<u32> = Vec::new();
                let mut lines: Vec<SharedString> = Vec::new();
                for i in kept() {
                    let cell = |c: usize| r[i].get(c).cloned().unwrap_or_default();
                    if days.last() != Some(&cell(0)) { days.push(cell(0)); counts.push(0); }
                    if let Some(n) = counts.last_mut() { *n += 1; }
                    lines.push(copy::TL_ROW().replace("{merchant}", &cell(1)).replace("{amount}", &cell(2)).into());
                }
                (days, counts, lines)
            });
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::TL_SEARCH()).placeholder(copy::TL_PLACEHOLDER()).clear(copy::TL_CLEAR()).value(Prop::bind(move || SharedString::from(query.get())))
                        .on_change(move |q: &String| query.set(q.clone()))
                )
                .child(
                    sticky_header().label(copy::TL_LABEL()).sections(Prop::bind(move || grouped().0)).counts(Prop::bind(move || grouped().1)).rows(Prop::bind(move || grouped().2))
                        .variant(Prop::bind(move || match props.variant.get() { TransactionListVariant::Band => StickyHeaderVariant::Band, TransactionListVariant::Rule => StickyHeaderVariant::Rule }))
                        .on_select(move |i: &u32| cx.emit(TransactionListEvent::Select(kept().get(*i as usize).copied().unwrap_or_default() as u32)))
                )
        })
    })
}
