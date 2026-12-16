//! 2433 DistrictMap: the district map: districts as tabs, every district centre plotted with the chosen one marked, and the chosen district's figures. (compose 5fb7f096)

use ely_nsh_base::{KpiStripVariant, ScatterChartVariant, SegmentedNavVariant, StackVariant, kpi_strip, scatter_chart, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DistrictMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DistrictMapProps {
    /// The districts.
    #[prop(default)]
    pub districts: Prop<Vec<SharedString>>,
    /// Each district's centre: east and north, in km.
    #[prop(default)]
    pub centres: Prop<Vec<Vec<f64>>>,
    /// Each district's population, area, streets and grids.
    #[prop(default)]
    pub figures: Prop<Vec<Vec<SharedString>>>,
    /// Dots or bubbles.
    #[prop(default)]
    pub variant: Prop<DistrictMapVariant>,
}

/// The looks of [`DistrictMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DistrictMapVariant {
    /// Dots.
    #[default]
    Scatter,
    /// Bubbles.
    Bubble,
}

/// What a [`DistrictMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DistrictMapEvent {
    /// A district was chosen.
    #[args(district)]
    Select(u32),
}

/// the district map: districts as tabs, every district centre plotted with the chosen one marked, and the chosen district's figures.
#[component]
pub fn DistrictMap(props: DistrictMapProps, cx: Scope<DistrictMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(0u32);
            let marks = move || props.centres.with(|c| c.iter().enumerate().map(|(i, xy)| vec![if i as u32 == at.get() { 1.0 } else { 0.0 }, xy.first().copied().unwrap_or(0.0), xy.get(1).copied().unwrap_or(0.0), 2.0]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::DM_DISTRICTS()).items(props.districts).current(Prop::bind(move || at.get())).variant(SegmentedNavVariant::Strip)
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(DistrictMapEvent::Select(*i)) })
                )
                .child(
                    scatter_chart().label(copy::DM_MAP()).series(split(copy::DM_SERIES())).points(Prop::bind(marks)).units(split(copy::DM_UNITS()))
                        .variant(Prop::bind(move || match props.variant.get() { DistrictMapVariant::Scatter => ScatterChartVariant::Scatter, DistrictMapVariant::Bubble => ScatterChartVariant::Bubble }))
                )
                .child(
                    kpi_strip().label(copy::DM_FIGURES()).items(split(copy::DM_TERMS())).values(Prop::bind(move || props.figures.with(|f| f.get(at.get() as usize).cloned().unwrap_or_default()))).variant(KpiStripVariant::Strip)
                )
        })
    })
}
