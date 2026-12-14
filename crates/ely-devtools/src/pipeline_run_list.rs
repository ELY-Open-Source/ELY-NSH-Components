//! 1179 PipelineRunList: recent pipeline runs: a filter by result, the run durations as a trace, and a table of runs with branch, result and duration. (compose 849b3d11)

use ely_nsh_base::{DataTableVariant, Size, StackVariant, data_table, segmented_control, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PipelineRunList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PipelineRunListProps {
    /// Each run's name or number.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each run's branch.
    #[prop(default)]
    pub branches: Prop<Vec<SharedString>>,
    /// Each run: 0 passed, 1 failed, 2 running.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each run's duration in minutes.
    #[prop(default)]
    pub minutes: Prop<Vec<f64>>,
    /// Outline, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<PipelineRunListVariant>,
}

/// The looks of [`PipelineRunList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PipelineRunListVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`PipelineRunList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PipelineRunListEvent {
    /// A run was opened: its index.
    #[args(run)]
    Open(u32),
}

/// recent pipeline runs: a filter by result, the run durations as a trace, and a table of runs with branch, result and duration.
#[component]
pub fn PipelineRunList(props: PipelineRunListProps, cx: Scope<PipelineRunListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let show = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.states.with(|s| s.iter().enumerate().filter(|(_, x)| show.get() == 0 || **x + 1 == show.get()).map(|(i, _)| i).collect::<Vec<_>>());
            let rows = move || props.names.with(|n| props.branches.with(|b| props.states.with(|s| props.minutes.with(|m| keep().into_iter().map(|i| vec![
                n.get(i).cloned().unwrap_or_default(), b.get(i).cloned().unwrap_or_default(),
                SharedString::from(ely_nsh_base::copy::parts(copy::PL_STATES()).into_iter().nth(s.get(i).copied().unwrap_or(0).min(2) as usize).unwrap_or_default()),
                SharedString::from(copy::PL_MINUTES().replace("{n}", &format!("{:.1}", m.get(i).copied().unwrap_or(0.0))))]).collect::<Vec<_>>()))));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::PL_FILTER()).items(split(copy::PL_FILTERS())).value(Prop::bind(move || show.get())).size(Size::Small).on_change(move |i: &u32| show.set(*i))
                )
                .child(
                    sparkline().label(copy::PL_TREND()).unit(copy::PL_UNIT()).size(Size::Large).values(Prop::bind(move || props.minutes.with(|m| keep().into_iter().rev().map(|i| m.get(i).copied().unwrap_or(0.0)).collect::<Vec<_>>())))
                )
                .child(
                    data_table().label(copy::PL_LABEL()).columns(split(copy::PL_COLUMNS())).rows(Prop::bind(rows)).empty(copy::PL_EMPTY()).sort(copy::PL_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { PipelineRunListVariant::Outline => DataTableVariant::Outline, PipelineRunListVariant::Striped => DataTableVariant::Striped, PipelineRunListVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(PipelineRunListEvent::Open(*at as u32)) } })
                )
        })
    })
}
