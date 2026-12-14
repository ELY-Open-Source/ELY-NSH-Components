//! 2376 UsageByHour: electricity by the hour: the range to show, and use each hour split into peak, shoulder and off-peak. (compose df1b3680)

use ely_nsh_base::{BarChartVariant, Size, StackVariant, bar_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UsageByHour`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UsageByHourProps {
    /// The hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Peak, shoulder and off-peak use, one value per hour.
    #[prop(default)]
    pub usage: Prop<Vec<Vec<f64>>>,
    /// The range shown.
    #[prop(default)]
    pub range: Prop<u32>,
    /// Stacked or grouped.
    #[prop(default)]
    pub variant: Prop<UsageByHourVariant>,
}

/// The looks of [`UsageByHour`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UsageByHourVariant {
    /// Stacked.
    #[default]
    Stacked,
    /// Grouped.
    Grouped,
}

/// What a [`UsageByHour`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UsageByHourEvent {
    /// The range changed.
    #[args(range)]
    Range(u32),
}

/// electricity by the hour: the range to show, and use each hour split into peak, shoulder and off-peak.
#[component]
pub fn UsageByHour(props: UsageByHourProps, cx: Scope<UsageByHourEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::UH_RANGE()).items(split(copy::UH_RANGES())).value(props.range).size(Size::Small).on_change(move |i: &u32| cx.emit(UsageByHourEvent::Range(*i)))
                )
                .child(
                    bar_chart().label(copy::UH_TITLE()).series(split(copy::UH_SERIES())).values(props.usage).categories(props.hours).unit(copy::UH_KWH())
                        .variant(Prop::bind(move || match props.variant.get() { UsageByHourVariant::Stacked => BarChartVariant::Stacked, UsageByHourVariant::Grouped => BarChartVariant::Grouped }))
                )
        })
    })
}
