//! 2489 PatrolMap: the patrol map: the units plotted by what they are doing, a legend for the states, and each unit with its beat. (compose 13cd6e1b)

use ely_nsh_base::{ChartLegendVariant, ScatterChartVariant, Size, StackVariant, chart_legend, list, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PatrolMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PatrolMapProps {
    /// The units.
    #[prop(default)]
    pub units: Prop<Vec<SharedString>>,
    /// Each unit's beat.
    #[prop(default)]
    pub beats: Prop<Vec<SharedString>>,
    /// Each unit: state, east, north, in km.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<PatrolMapVariant>,
}

/// The looks of [`PatrolMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PatrolMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`PatrolMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PatrolMapEvent {
    /// A unit was chosen.
    #[args(unit)]
    Select(u32),
}

/// the patrol map: the units plotted by what they are doing, a legend for the states, and each unit with its beat.
#[component]
pub fn PatrolMap(props: PatrolMapProps, cx: Scope<PatrolMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let marks = move || props.points.with(|p| p.iter().map(|r| { let mut r = r.clone(); r.resize(3, 0.0); r.push(1.0); r }).collect::<Vec<_>>());
            stack().variant(StackVariant::Row)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            scatter_chart().label(copy::PM_MAP()).series(split(copy::PM_STATES())).points(Prop::bind(marks)).units(split(copy::PM_UNITS()))
                                .variant(Prop::bind(move || match props.variant.get() { PatrolMapVariant::Scatter => ScatterChartVariant::Scatter, PatrolMapVariant::Bubble => ScatterChartVariant::Bubble }))
                        )
                        .child(
                            chart_legend().label(copy::PM_LEGEND()).items(split(copy::PM_STATES())).hidden(copy::PM_HIDDEN()).variant(ChartLegendVariant::Column)
                        )
                )
                .child(
                    list().label(copy::PM_LIST()).items(props.units).descriptions(props.beats).empty(copy::PM_NONE()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(PatrolMapEvent::Select(*i)))
                )
        })
    })
}
