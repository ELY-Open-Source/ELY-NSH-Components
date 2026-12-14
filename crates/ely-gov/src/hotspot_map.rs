//! 2504 HotspotMap: crime hotspots: the offence to show, offences by area and weekday in a heat grid, and the three busiest areas. (compose 13cd6e1b)

use ely_nsh_base::{HeatmapVariant, ListVariant, SegmentedNavVariant, Size, StackVariant, heatmap, list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HotspotMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HotspotMapProps {
    /// The offences.
    #[prop(default)]
    pub offences: Prop<Vec<SharedString>>,
    /// The offence shown.
    #[prop(default)]
    pub offence: Prop<u32>,
    /// The areas, one row each.
    #[prop(default)]
    pub areas: Prop<Vec<SharedString>>,
    /// Offences per weekday, one list per area.
    #[prop(default)]
    pub counts: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<HotspotMapVariant>,
}

/// The looks of [`HotspotMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HotspotMapVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`HotspotMap`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HotspotMapEvent {
    /// Another offence was chosen.
    #[args(offence)]
    Offence(u32),
    /// An area was chosen.
    #[args(area)]
    Select(u32),
}

/// crime hotspots: the offence to show, offences by area and weekday in a heat grid, and the three busiest areas.
#[component]
pub fn HotspotMap(props: HotspotMapProps, cx: Scope<HotspotMapEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let top = move || { let mut t: Vec<(usize, f64)> = props.counts.with(|c| c.iter().map(|r| r.iter().sum::<f64>()).enumerate().collect()); t.sort_by(|a, b| b.1.total_cmp(&a.1)); t.truncate(3); t };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::HS_OFFENCES()).items(props.offences).current(props.offence).variant(SegmentedNavVariant::Open)
                        .on_change(move |i: &u32| cx.emit(HotspotMapEvent::Offence(*i)))
                )
                .child(
                    heatmap().label(copy::HS_GRID()).rows(props.areas).columns(split(copy::HS_DAYS())).values(props.counts).legend(split(copy::HS_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { HotspotMapVariant::Cells => HeatmapVariant::Cells, HotspotMapVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(HotspotMapEvent::Select(*i)))
                )
                .child(
                    list().label(copy::HS_TOP()).items(Prop::bind(move || top().into_iter().map(|(i, _)| props.areas.with(|a| a.get(i).cloned().unwrap_or_default())).collect::<Vec<_>>()))
                        .descriptions(Prop::bind(move || top().into_iter().map(|(_, n)| SharedString::from(copy::HS_COUNT().replace("{n}", &format!("{n:.0}")))).collect::<Vec<_>>())).empty(copy::HS_NONE()).variant(ListVariant::Index).size(Size::Small)
                )
        })
    })
}
