//! 2062 RealtimeTraffic: readers on the site now: the live count with its change, readers per minute over the last half hour, and the sources they come from. (compose 91068e5b)

use ely_nsh_base::{BarChartVariant, LineChartVariant, StackVariant, StatCardVariant, bar_chart, line_chart, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RealtimeTraffic`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RealtimeTrafficProps {
    /// Readers on the site now.
    #[prop(default)]
    pub now: Prop<SharedString>,
    /// The change on the hour before.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// Readers each minute, oldest first.
    #[prop(default)]
    pub minutes: Prop<Vec<f64>>,
    /// The minute marks.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Where readers come from.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Each source's share, 0 to 100.
    #[prop(default)]
    pub shares: Prop<Vec<f64>>,
    /// A line or an area.
    #[prop(default)]
    pub variant: Prop<RealtimeTrafficVariant>,
}

/// The looks of [`RealtimeTraffic`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RealtimeTrafficVariant {
    /// A line.
    #[default]
    Line,
    /// An area.
    Area,
}

/// readers on the site now: the live count with its change, readers per minute over the last half hour, and the sources they come from.
#[component]
pub fn RealtimeTraffic(props: RealtimeTrafficProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stat_card().label(copy::RT_NOW()).value(props.now).delta(props.change).up(copy::RT_UP()).down(copy::RT_DOWN()).period(copy::RT_PERIOD()).variant(StatCardVariant::Ink)
                        .trend(Prop::bind(move || props.minutes.with(|m| m.iter().map(|v| *v as f32).collect::<Vec<_>>())))
                )
                .child(
                    line_chart().label(copy::RT_CHART()).series(vec![SharedString::from(copy::RT_SERIES())]).ticks(props.ticks).unit("")
                        .values(Prop::bind(move || props.minutes.with(|m| m.iter().map(|v| vec![*v]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { RealtimeTrafficVariant::Line => LineChartVariant::Line, RealtimeTrafficVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    bar_chart().label(copy::RT_SOURCES()).series(vec![SharedString::from(copy::RT_SHARE())]).categories(props.sources).unit("%").variant(BarChartVariant::Grouped)
                        .values(Prop::bind(move || props.shares.with(|s| s.iter().map(|v| vec![*v]).collect::<Vec<_>>())))
                )
        })
    })
}
