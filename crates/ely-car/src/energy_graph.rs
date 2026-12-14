//! 1708 EnergyGraph: where the energy went, driving, climate and the rest stacked per day, over a day, week or month. (compose eaaaed5c)

use ely_nsh_base::{BarChartVariant, Size, StackVariant, bar_chart, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnergyGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnergyGraphProps {
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Driving, climate and other, one list each.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// 0 day, 1 week, 2 month.
    #[prop(default)]
    pub range: Prop<u32>,
    /// Stacked or grouped bars.
    #[prop(default)]
    pub variant: Prop<EnergyGraphVariant>,
}

/// The looks of [`EnergyGraph`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnergyGraphVariant {
    /// Stacked.
    #[default]
    Stacked,
    /// Grouped.
    Grouped,
}

/// What a [`EnergyGraph`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EnergyGraphEvent {
    /// Another range was chosen.
    #[args(range)]
    Range(u32),
}

/// where the energy went, driving, climate and the rest stacked per day, over a day, week or month.
#[component]
pub fn EnergyGraph(props: EnergyGraphProps, cx: Scope<EnergyGraphEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::EG_RANGE()).items(split(copy::EG_RANGES())).current(props.range).size(Size::Small).on_change(move |i: &u32| cx.emit(EnergyGraphEvent::Range(*i)))
                )
                .child(
                    bar_chart().label(copy::EG_LABEL()).series(split(copy::EG_SERIES())).values(props.values).categories(props.days).unit(copy::EG_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { EnergyGraphVariant::Stacked => BarChartVariant::Stacked, EnergyGraphVariant::Grouped => BarChartVariant::Grouped }))
                )
        })
    })
}
