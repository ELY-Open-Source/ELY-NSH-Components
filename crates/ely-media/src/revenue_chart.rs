//! 2025 RevenueChart: what a channel earns: ads, members, tips and shop stacked by month, with the total for the span. (compose 91068e5b)

use ely_nsh_base::{BarChartVariant, DescriptionListVariant, NumberDisplayVariant, Size, StackVariant, bar_chart, description_list, number_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RevenueChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RevenueChartProps {
    /// The months.
    #[prop(default)]
    pub months: Prop<Vec<SharedString>>,
    /// Each stream's earnings by month: ads, members, tips, shop.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// The currency.
    #[prop(default)]
    pub currency: Prop<SharedString>,
    /// Stacked or grouped bars.
    #[prop(default)]
    pub variant: Prop<RevenueChartVariant>,
}

/// The looks of [`RevenueChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RevenueChartVariant {
    /// Stacked.
    #[default]
    Stacked,
    /// Grouped.
    Grouped,
}

/// What a [`RevenueChart`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RevenueChartEvent {
    /// A month was read.
    #[args(month)]
    Hover(u32),
}

/// what a channel earns: ads, members, tips and shop stacked by month, with the total for the span.
#[component]
pub fn RevenueChart(props: RevenueChartProps, cx: Scope<RevenueChartEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    number_display().label(copy::RC_TOTAL()).unit(props.currency).decimals(2u32).variant(NumberDisplayVariant::Plain).size(Size::Large)
                        .value(Prop::bind(move || props.values.with(|v| v.iter().flatten().sum::<f64>())))
                )
                .child(
                    bar_chart().label(copy::RC_TITLE()).series(split(copy::RC_STREAMS())).values(props.values).categories(props.months).unit(props.currency)
                        .variant(Prop::bind(move || match props.variant.get() { RevenueChartVariant::Stacked => BarChartVariant::Stacked, RevenueChartVariant::Grouped => BarChartVariant::Grouped }))
                        .on_hover(move |i: &Option<u32>| if let Some(i) = i { cx.emit(RevenueChartEvent::Hover(*i)) })
                )
                .child(
                    description_list().terms(split(copy::RC_STREAMS())).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || props.values.with(|v| v.iter().map(|s| SharedString::from(format!("{:.2} {}", s.iter().sum::<f64>(), props.currency.get()))).collect::<Vec<_>>())))
                )
        })
    })
}
