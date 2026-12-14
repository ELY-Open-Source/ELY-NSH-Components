//! 1438 StorageUsage: where the space goes: the space free as a reading with its trend, and the media, proxies, cache and renders as slices by size. (compose dd463052)

use ely_nsh_base::{PieChartVariant, StackVariant, StatCardVariant, pie_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StorageUsage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StorageUsageProps {
    /// The space free, as shown.
    #[prop(default)]
    pub free: Prop<SharedString>,
    /// The space free over recent days.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The kinds of files.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each kind's size in gigabytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// A pie or donut.
    #[prop(default)]
    pub variant: Prop<StorageUsageVariant>,
}

/// The looks of [`StorageUsage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StorageUsageVariant {
    /// A pie.
    #[default]
    Pie,
    /// A donut with the total.
    Donut,
}

/// where the space goes: the space free as a reading with its trend, and the media, proxies, cache and renders as slices by size.
#[component]
pub fn StorageUsage(props: StorageUsageProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::SU_FREE()).value(props.free).period(copy::SU_PERIOD()).up(copy::SU_UP()).down(copy::SU_DOWN()).trend(props.trend).variant(StatCardVariant::Plate)
                )
                .child(
                    pie_chart().label(copy::SU_MAP()).slices(props.kinds).values(props.sizes).unit(copy::SU_UNIT()).total(copy::SU_TOTAL())
                        .variant(Prop::bind(move || match props.variant.get() { StorageUsageVariant::Pie => PieChartVariant::Pie, StorageUsageVariant::Donut => PieChartVariant::Donut }))
                )
        })
    })
}
