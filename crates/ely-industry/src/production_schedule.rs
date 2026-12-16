//! 2223 ProductionSchedule: the production plan: units planned per line per day as a grid with totals, a cell to open, and the week shown. (compose 247baaca)

use ely_nsh_base::{HeadingVariant, PivotTableVariant, StackVariant, heading, pivot_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ProductionSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ProductionScheduleProps {
    /// Each line.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each day.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Units planned per line per day.
    #[prop(default)]
    pub quantities: Prop<Vec<Vec<f64>>>,
    /// The week shown.
    #[prop(default)]
    pub week: Prop<SharedString>,
    /// Heat or plain.
    #[prop(default)]
    pub variant: Prop<ProductionScheduleVariant>,
}

/// The looks of [`ProductionSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ProductionScheduleVariant {
    /// Heat.
    #[default]
    Heat,
    /// Plain.
    Plain,
}

/// What a [`ProductionSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ProductionScheduleEvent {
    /// A line was opened.
    #[args(line)]
    Open(u32),
}

/// the production plan: units planned per line per day as a grid with totals, a cell to open, and the week shown.
#[component]
pub fn ProductionSchedule(props: ProductionScheduleProps, cx: Scope<ProductionScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::PR_TITLE()).index(props.week).variant(HeadingVariant::Section)
                )
                .child(
                    pivot_table().label(copy::PR_TITLE()).row_field(copy::PR_LINE()).column_field(copy::PR_DAY()).rows(props.lines).columns(props.days).values(props.quantities).total(copy::PR_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { ProductionScheduleVariant::Heat => PivotTableVariant::Heat, ProductionScheduleVariant::Plain => PivotTableVariant::Plain }))
                        .on_select(move |i: &u32| cx.emit(ProductionScheduleEvent::Open(*i)))
                )
        })
    })
}
