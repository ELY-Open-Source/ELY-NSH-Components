//! 0523 CashbackTracker: cashback earned this year on a stat card with its months traced, and where it came from as tiles by category. (compose e926d1c2)

use ely_nsh_base::{StackVariant, StatCardVariant, TreemapVariant, stack, stat_card, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CashbackTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CashbackTrackerProps {
    /// Cashback this year, as the caller writes it.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// The change on last month, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// Cashback per month, oldest first.
    #[prop(default)]
    pub monthly: Prop<Vec<f32>>,
    /// The category names.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// Cashback per category.
    #[prop(default)]
    pub amounts: Prop<Vec<f64>>,
    /// The currency code.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Filled or outlined tiles.
    #[prop(default)]
    pub variant: Prop<CashbackTrackerVariant>,
}

/// The looks of [`CashbackTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CashbackTrackerVariant {
    /// Filled tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// cashback earned this year on a stat card with its months traced, and where it came from as tiles by category.
#[component]
pub fn CashbackTracker(props: CashbackTrackerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::CT_TOTAL()).value(props.total).delta(props.change).up(copy::CT_UP()).down(copy::CT_DOWN()).period(copy::CT_PERIOD()).trend(props.monthly).variant(StatCardVariant::Plate)
                )
                .child(
                    treemap().label(copy::CT_SOURCES()).items(props.categories).values(props.amounts).unit(props.currency)
                        .variant(Prop::bind(move || match props.variant.get() { CashbackTrackerVariant::Tiles => TreemapVariant::Tiles, CashbackTrackerVariant::Outline => TreemapVariant::Outline }))
                )
        })
    })
}
