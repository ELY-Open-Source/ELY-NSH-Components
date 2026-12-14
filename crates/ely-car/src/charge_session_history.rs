//! 1699 ChargeSessionHistory: past charging sessions in a table of date, place, energy and cost, a page at a time. (compose eaaaed5c)

use ely_nsh_base::{DataTableVariant, StackVariant, data_table, pagination, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChargeSessionHistory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChargeSessionHistoryProps {
    /// Each session: date, place, energy, cost.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// The page shown, from 1.
    #[prop(default)]
    pub page: Prop<u32>,
    /// How many pages there are.
    #[prop(default)]
    pub pages: Prop<u32>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<ChargeSessionHistoryVariant>,
}

/// The looks of [`ChargeSessionHistory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChargeSessionHistoryVariant {
    /// Outline.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// Ledger.
    Ledger,
}

/// What a [`ChargeSessionHistory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChargeSessionHistoryEvent {
    /// Another page was chosen.
    #[args(page)]
    Page(u32),
    /// A session was picked.
    #[args(session)]
    Pick(u32),
}

/// past charging sessions in a table of date, place, energy and cost, a page at a time.
#[component]
pub fn ChargeSessionHistory(props: ChargeSessionHistoryProps, cx: Scope<ChargeSessionHistoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::CI_LABEL()).columns(split(copy::CI_COLUMNS())).rows(props.rows).empty(copy::CI_EMPTY()).sort(copy::CI_SORT())
                        .variant(Prop::bind(move || match props.variant.get() { ChargeSessionHistoryVariant::Outline => DataTableVariant::Outline, ChargeSessionHistoryVariant::Striped => DataTableVariant::Striped, ChargeSessionHistoryVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ChargeSessionHistoryEvent::Pick(*i)))
                )
                .child(
                    pagination().page(props.page).total(props.pages).label(copy::CI_PAGES()).previous(copy::CI_PREVIOUS()).next(copy::CI_NEXT()).page_label(copy::CI_PAGE()).ellipsis(copy::CI_MORE())
                        .on_change(move |p: &u32| cx.emit(ChargeSessionHistoryEvent::Page(*p)))
                )
        })
    })
}
