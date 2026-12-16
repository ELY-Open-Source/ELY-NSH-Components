//! 0912 HeartRateCard: heart rate from a wearable: the beats per minute now against resting with its recent trace, and the minutes spent in each heart rate zone today. (compose 7c58d73b)

use ely_nsh_base::{BarChartVariant, StackVariant, StatCardVariant, bar_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HeartRateCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HeartRateCardProps {
    /// Beats per minute now.
    #[prop(default)]
    pub bpm: Prop<f64>,
    /// Resting beats per minute.
    #[prop(default)]
    pub resting: Prop<f64>,
    /// Recent readings, oldest first.
    #[prop(default)]
    pub recent: Prop<Vec<f64>>,
    /// Minutes today in each of the five zones.
    #[prop(default)]
    pub zones: Prop<Vec<f64>>,
    /// Plate or ink card.
    #[prop(default)]
    pub variant: Prop<HeartRateCardVariant>,
}

/// The looks of [`HeartRateCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HeartRateCardVariant {
    /// A plate card.
    #[default]
    Plate,
    /// An ink card.
    Ink,
}

/// heart rate from a wearable: the beats per minute now against resting with its recent trace, and the minutes spent in each heart rate zone today.
#[component]
pub fn HeartRateCard(props: HeartRateCardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::HR_NOW()).up(copy::HR_UP()).down(copy::HR_DOWN()).period(copy::HR_PERIOD())
                        .value(Prop::bind(move || SharedString::from(format!("{:.0} {}", props.bpm.get(), copy::HR_BPM()))))
                        .delta(Prop::bind(move || SharedString::from(format!("{:+.0}", props.bpm.get() - props.resting.get()))))
                        .trend(Prop::bind(move || props.recent.with(|r| r.iter().map(|x| *x as f32).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { HeartRateCardVariant::Plate => StatCardVariant::Plate, HeartRateCardVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    bar_chart().label(copy::HR_ZONES()).series(vec![SharedString::from(copy::HR_MINUTES())]).categories(split(copy::HR_ZONE_NAMES())).values(Prop::bind(move || vec![props.zones.get()])).unit(copy::HR_MIN()).variant(BarChartVariant::Histogram)
                )
        })
    })
}
