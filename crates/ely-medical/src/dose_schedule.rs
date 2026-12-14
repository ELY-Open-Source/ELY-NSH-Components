//! 0895 DoseSchedule: the day's doses as a grid: each medicine in a row against morning, midday, evening and night, the tablets in each cell shaded by count. (compose 3d84b62d)

use ely_nsh_base::{HeatmapVariant, PanelVariant, heatmap, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DoseSchedule`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DoseScheduleProps {
    /// The medicines.
    #[prop(default)]
    pub medicines: Prop<Vec<SharedString>>,
    /// Each medicine's tablets at morning, midday, evening, night.
    #[prop(default)]
    pub doses: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<DoseScheduleVariant>,
}

/// The looks of [`DoseSchedule`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DoseScheduleVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`DoseSchedule`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DoseScheduleEvent {
    /// A cell was opened.
    #[args(cell)]
    Open(u32),
}

/// the day's doses as a grid: each medicine in a row against morning, midday, evening and night, the tablets in each cell shaded by count.
#[component]
pub fn DoseSchedule(props: DoseScheduleProps, cx: Scope<DoseScheduleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let total = move || props.doses.with(|d| d.iter().flatten().sum::<f64>());
            panel().title(copy::DD_TITLE()).meta(Prop::bind(move || SharedString::from(copy::DD_TOTAL().replace("{n}", &format!("{:.0}", total()))))).variant(PanelVariant::Ruled)
                .child(
                    heatmap().label(copy::DD_GRID()).rows(props.medicines).columns(split(copy::DD_TIMES())).values(props.doses).legend(split(copy::DD_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { DoseScheduleVariant::Cells => HeatmapVariant::Cells, DoseScheduleVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(DoseScheduleEvent::Open(*i)))
                )
        })
    })
}
