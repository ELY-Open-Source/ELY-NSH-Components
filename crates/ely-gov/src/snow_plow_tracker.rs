//! 2484 SnowPlowTracker: tracking the snow ploughs: when positions last came in, the ploughs plotted by what they are doing, and each plough's route and progress. (compose 5fb7f096)

use ely_nsh_base::{RelativeTimeVariant, ScatterChartVariant, Size, StackVariant, data_table, relative_time, scatter_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SnowPlowTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SnowPlowTrackerProps {
    /// Each plough: state, east, north, in km.
    #[prop(default)]
    pub points: Prop<Vec<Vec<f64>>>,
    /// Each plough: name, route, state, done.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// When positions came in, ms since the epoch.
    #[prop(default)]
    pub updated: Prop<f64>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<SnowPlowTrackerVariant>,
}

/// The looks of [`SnowPlowTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SnowPlowTrackerVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`SnowPlowTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SnowPlowTrackerEvent {
    /// A plough was chosen.
    #[args(plough)]
    Select(u32),
}

/// tracking the snow ploughs: when positions last came in, the ploughs plotted by what they are doing, and each plough's route and progress.
#[component]
pub fn SnowPlowTracker(props: SnowPlowTrackerProps, cx: Scope<SnowPlowTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let marks = move || props.points.with(|p| p.iter().map(|r| { let mut r = r.clone(); r.resize(3, 0.0); r.push(1.0); r }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    relative_time().time(props.updated).label(copy::SP_UPDATED()).units(split(copy::SP_UNITS())).variant(RelativeTimeVariant::Stamp)
                )
                .child(
                    scatter_chart().label(copy::SP_MAP()).series(split(copy::SP_STATES())).points(Prop::bind(marks)).units(split(copy::SP_AXES()))
                        .variant(Prop::bind(move || match props.variant.get() { SnowPlowTrackerVariant::Scatter => ScatterChartVariant::Scatter, SnowPlowTrackerVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    data_table().label(copy::SP_TABLE()).columns(split(copy::SP_COLUMNS())).rows(props.rows).empty(copy::SP_NONE()).sort(copy::SP_SORT()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(SnowPlowTrackerEvent::Select(*i)))
                )
        })
    })
}
