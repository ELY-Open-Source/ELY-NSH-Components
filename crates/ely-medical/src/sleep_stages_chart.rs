//! 0914 SleepStagesChart: sleep by stage: each night's minutes awake, in REM, light and deep sleep as bars, and last night's split as a donut with the total. (compose 3d84b62d)

use ely_nsh_base::{BarChartVariant, PanelVariant, PieChartVariant, bar_chart, panel, pie_chart};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SleepStagesChart`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SleepStagesChartProps {
    /// Last night's date.
    #[prop(default)]
    pub night: Prop<SharedString>,
    /// The nights.
    #[prop(default)]
    pub nights: Prop<Vec<SharedString>>,
    /// Minutes per night for awake, REM, light, deep.
    #[prop(default)]
    pub stages: Prop<Vec<Vec<f64>>>,
    /// Stacked or side-by-side bars.
    #[prop(default)]
    pub variant: Prop<SleepStagesChartVariant>,
}

/// The looks of [`SleepStagesChart`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SleepStagesChartVariant {
    /// Stacked bars.
    #[default]
    Stacked,
    /// Side-by-side bars.
    Grouped,
}

/// sleep by stage: each night's minutes awake, in REM, light and deep sleep as bars, and last night's split as a donut with the total.
#[component]
pub fn SleepStagesChart(props: SleepStagesChartProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.night).variant(PanelVariant::Ruled)
                .child(
                    pie_chart().label(copy::SS_LAST()).slices(split(copy::SS_STAGES())).unit(copy::SS_MIN()).total(copy::SS_TOTAL()).variant(PieChartVariant::Donut)
                        .values(Prop::bind(move || props.stages.with(|s| s.iter().map(|x| x.last().copied().unwrap_or(0.0)).collect::<Vec<_>>())))
                )
                .child(
                    bar_chart().label(copy::SS_NIGHTS()).series(split(copy::SS_STAGES())).categories(props.nights).values(props.stages).unit(copy::SS_MIN())
                        .variant(Prop::bind(move || match props.variant.get() { SleepStagesChartVariant::Stacked => BarChartVariant::Stacked, SleepStagesChartVariant::Grouped => BarChartVariant::Grouped }))
                )
        })
    })
}
