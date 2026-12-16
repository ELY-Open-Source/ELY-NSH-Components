//! 1773 ParkingZones: where to leave a bike: each zone near the user by the hour as cells darker where more spaces are free, and a line on parking only inside a zone. (compose cd2e5442)

use ely_nsh_base::{CalloutVariant, HeatmapVariant, StackVariant, callout, heatmap, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParkingZones`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParkingZonesProps {
    /// The zones.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// The hours across.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Spaces free in each zone each hour, 0 to 1.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Cells or dots.
    #[prop(default)]
    pub variant: Prop<ParkingZonesVariant>,
}

/// The looks of [`ParkingZones`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParkingZonesVariant {
    /// Cells.
    #[default]
    Cells,
    /// Dots.
    Dots,
}

/// What a [`ParkingZones`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParkingZonesEvent {
    /// A zone was picked.
    #[args(zone)]
    Select(u32),
}

/// where to leave a bike: each zone near the user by the hour as cells darker where more spaces are free, and a line on parking only inside a zone.
#[component]
pub fn ParkingZones(props: ParkingZonesProps, cx: Scope<ParkingZonesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heatmap().label(copy::PZ_LABEL()).rows(props.zones).columns(props.hours).values(props.values).legend(split(copy::PZ_LEGEND()))
                        .variant(Prop::bind(move || match props.variant.get() { ParkingZonesVariant::Cells => HeatmapVariant::Cells, ParkingZonesVariant::Dots => HeatmapVariant::Dots }))
                        .on_select(move |i: &u32| cx.emit(ParkingZonesEvent::Select(*i)))
                )
                .child(
                    callout().title(copy::PZ_RULE()).body(copy::PZ_RULE_BODY()).variant(CalloutVariant::Warning)
                )
        })
    })
}
