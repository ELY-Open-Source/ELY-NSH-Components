//! 2522 BudgetTransparency: the city budget in the open: the year, spending by department as tiles, and each department's budget against what it spent. (compose 5fb7f096)

use ely_nsh_base::{BarChartVariant, Size, StackVariant, TreemapVariant, bar_chart, segmented_control, stack, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BudgetTransparency`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BudgetTransparencyProps {
    /// The years.
    #[prop(default)]
    pub years: Prop<Vec<SharedString>>,
    /// The year shown.
    #[prop(default)]
    pub year: Prop<u32>,
    /// The departments.
    #[prop(default)]
    pub departments: Prop<Vec<SharedString>>,
    /// Each department's budget, in millions.
    #[prop(default)]
    pub budget: Prop<Vec<f64>>,
    /// What each department spent, in millions.
    #[prop(default)]
    pub spent: Prop<Vec<f64>>,
    /// Filled or outlined tiles.
    #[prop(default)]
    pub variant: Prop<BudgetTransparencyVariant>,
}

/// The looks of [`BudgetTransparency`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BudgetTransparencyVariant {
    /// Filled tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// What a [`BudgetTransparency`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BudgetTransparencyEvent {
    /// Another year was chosen.
    #[args(year)]
    Year(u32),
}

/// the city budget in the open: the year, spending by department as tiles, and each department's budget against what it spent.
#[component]
pub fn BudgetTransparency(props: BudgetTransparencyProps, cx: Scope<BudgetTransparencyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::BT_YEAR()).items(props.years).value(props.year).size(Size::Small).on_change(move |i: &u32| cx.emit(BudgetTransparencyEvent::Year(*i)))
                )
                .child(
                    treemap().label(copy::BT_SPENDING()).items(props.departments).values(props.spent).unit(copy::BT_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { BudgetTransparencyVariant::Tiles => TreemapVariant::Tiles, BudgetTransparencyVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    bar_chart().label(copy::BT_PLAN()).series(split(copy::BT_SERIES())).values(Prop::bind(move || vec![props.budget.get(), props.spent.get()])).categories(props.departments).unit(copy::BT_UNIT()).variant(BarChartVariant::Grouped)
                )
        })
    })
}
