//! 1193 RunnerStatus: the machines that run jobs: counts of idle, busy and offline runners, a filter by state, and each runner with its lamp, labels and load trace. (compose 82517136)

use ely_nsh_base::{KpiStripVariant, Size, StackVariant, StatusDotVariant, TextVariant, kpi_strip, segmented_control, sparkline, stack, status_dot, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RunnerStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RunnerStatusProps {
    /// The runners.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each runner: 0 idle, 1 busy, 2 offline.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each runner's labels, as one line.
    #[prop(default)]
    pub labels: Prop<Vec<SharedString>>,
    /// Each runner's recent load in percent.
    #[prop(default)]
    pub load: Prop<Vec<Vec<f64>>>,
    /// A strip or ink tally.
    #[prop(default)]
    pub variant: Prop<RunnerStatusVariant>,
}

/// The looks of [`RunnerStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RunnerStatusVariant {
    /// A strip.
    #[default]
    Strip,
    /// Ink.
    Ink,
}

/// the machines that run jobs: counts of idle, busy and offline runners, a filter by state, and each runner with its lamp, labels and load trace.
#[component]
pub fn RunnerStatus(props: RunnerStatusProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let show = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let tally = move |k: u32| props.states.with(|s| s.iter().filter(|x| (**x).min(2) == k).count());
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().filter(move |(i, _)| show.get() == 0 || props.states.with(|s| s.get(*i).copied().unwrap_or(0).min(2) + 1 == show.get())).map(move |(i, n)| { let s = props.states.with(|x| x.get(i).copied().unwrap_or(0).min(2));
                stack().variant(StackVariant::Row)
                    .child(status_dot().label(SharedString::from(ely_nsh_base::copy::parts(copy::RS_STATES()).into_iter().nth(s as usize).unwrap_or_default())).size(Size::Small)
                        .variant(match s { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                    .child(text().text(n))
                    .child(text().variant(TextVariant::Muted).text(props.labels.with(|l| l.get(i).cloned().unwrap_or_default())))
                    .child(sparkline().label(copy::RS_LOAD()).unit(copy::RS_UNIT()).values(props.load.with(|l| l.get(i).cloned().unwrap_or_default())).size(Size::Small)) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::RS_TALLY()).items(split(copy::RS_STATES())).values(Prop::bind(move || (0..3).map(|k| SharedString::from(tally(k).to_string())).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { RunnerStatusVariant::Strip => KpiStripVariant::Strip, RunnerStatusVariant::Ink => KpiStripVariant::Ink }))
                )
                .child(
                    segmented_control().label(copy::RS_FILTER()).items(split(copy::RS_FILTERS())).value(Prop::bind(move || show.get())).size(Size::Small).on_change(move |i: &u32| show.set(*i))
                )
                .child(
                    rows
                )
        })
    })
}
