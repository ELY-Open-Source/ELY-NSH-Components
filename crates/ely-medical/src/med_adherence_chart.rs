//! 0909 MedAdherenceChart: how well medicines have been taken: each week's days shaded by the share of doses taken, the share for the period on a ring, and the streak of full days. (compose 7c58d73b)

use ely_nsh_base::{BadgeVariant, HeatmapVariant, ProgressRingVariant, StackVariant, badge, heatmap, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MedAdherenceChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MedAdherenceChartProps {
    /// The weeks.
    #[prop(default)]
    pub weeks: Prop<Vec<SharedString>>,
    /// Each week's share taken per day, Monday first, 0 to 1.
    #[prop(default)]
    pub taken: Prop<Vec<Vec<f64>>>,
    /// Full days in a row.
    #[prop(default)]
    pub streak: Prop<u32>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<MedAdherenceChartVariant>,
}

/// The looks of [`MedAdherenceChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MedAdherenceChartVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// how well medicines have been taken: each week's days shaded by the share of doses taken, the share for the period on a ring, and the streak of full days.
#[component]
pub fn MedAdherenceChart(props: MedAdherenceChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let share = move || props.taken.with(|t| { let all = t.iter().flatten().collect::<Vec<_>>(); if all.is_empty() { 0.0 } else { all.iter().copied().sum::<f64>() / all.len() as f64 * 100.0 } });
            let streak = move || SharedString::from(copy::MH_STREAK().replace("{n}", &props.streak.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::MH_SHARE()).value(Prop::bind(share)).format(copy::MH_PERCENT()).variant(ProgressRingVariant::Segments)
                        )
                        .child(
                            badge().label(Prop::bind(streak)).announce(Prop::bind(streak)).variant(BadgeVariant::Accent)
                        )
                )
                .child(
                    heatmap().label(copy::MH_GRID()).rows(props.weeks).columns(split(copy::MH_DAYS())).values(props.taken).legend(split(copy::MH_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { MedAdherenceChartVariant::Cells => HeatmapVariant::Cells, MedAdherenceChartVariant::Dots => HeatmapVariant::Dots }))
                )
        })
    })
}
