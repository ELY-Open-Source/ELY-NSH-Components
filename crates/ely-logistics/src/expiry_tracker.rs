//! 0745 ExpiryTracker: stock nearing its expiry: units expiring per week as bars over a window picked on a segment, and the lots inside the window listed with their dates. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, ListVariant, StackVariant, bar_chart, list, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExpiryTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExpiryTrackerProps {
    /// The weeks ahead.
    #[prop(default)]
    pub weeks: Prop<Vec<SharedString>>,
    /// Units expiring each week.
    #[prop(default)]
    pub units: Prop<Vec<f64>>,
    /// The lots, soonest first.
    #[prop(default)]
    pub lots: Prop<Vec<SharedString>>,
    /// Each lot's expiry.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Each lot's week, from 0.
    #[prop(default)]
    pub within: Prop<Vec<u32>>,
    /// Grouped or histogram bars.
    #[prop(default)]
    pub variant: Prop<ExpiryTrackerVariant>,
}

/// The looks of [`ExpiryTracker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExpiryTrackerVariant {
    /// Grouped bars.
    #[default]
    Grouped,
    /// A histogram.
    Histogram,
}

/// What a [`ExpiryTracker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ExpiryTrackerEvent {
    /// A lot was picked.
    #[args(lot)]
    Select(u32),
}

/// stock nearing its expiry: units expiring per week as bars over a window picked on a segment, and the lots inside the window listed with their dates.
#[component]
pub fn ExpiryTracker(props: ExpiryTrackerProps, cx: Scope<ExpiryTrackerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let span = signal(1u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let weeks = move || (span.get() + 1) * 4;
            let shown = move || props.within.with(|w| (0..props.lots.with(|l| l.len())).filter(|&i| w.get(i).copied().unwrap_or(u32::MAX) < weeks()).collect::<Vec<_>>());
            let pick = move |all: Vec<SharedString>| shown().into_iter().map(|i| all.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::EX_WINDOW()).items(split(copy::EX_WINDOWS())).value(Prop::bind(move || span.get())).on_change(move |i: &u32| span.set(*i))
                )
                .child(
                    bar_chart().label(copy::EX_CHART()).series(split(copy::EX_SERIES())).unit(copy::EX_UNIT())
                        .categories(Prop::bind(move || props.weeks.get().into_iter().take(weeks() as usize).collect::<Vec<_>>()))
                        .values(Prop::bind(move || vec![props.units.get().into_iter().take(weeks() as usize).collect::<Vec<_>>()]))
                        .variant(Prop::bind(move || match props.variant.get() { ExpiryTrackerVariant::Grouped => BarChartVariant::Grouped, ExpiryTrackerVariant::Histogram => BarChartVariant::Histogram }))
                )
                .child(
                    list().label(copy::EX_LOTS()).items(Prop::bind(move || pick(props.lots.get()))).descriptions(Prop::bind(move || pick(props.dates.get()))).empty(copy::EX_NONE()).variant(ListVariant::Rows)
                        .on_select(move |i: &u32| if let Some(&at) = shown().get(*i as usize) { cx.emit(ExpiryTrackerEvent::Select(at as u32)) })
                )
        })
    })
}
