//! 2476 ParkingOccupancy: parking across the city: how full all lots are on a ring, the free spaces in big digits, and each lot with its free spaces. (compose 13cd6e1b)

use ely_nsh_base::{ProgressRingVariant, SegmentDisplayVariant, Size, StackVariant, list, progress_ring, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ParkingOccupancy`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ParkingOccupancyProps {
    /// The car parks.
    #[prop(default)]
    pub lots: Prop<Vec<SharedString>>,
    /// Free spaces in each.
    #[prop(default)]
    pub free: Prop<Vec<u32>>,
    /// Spaces in each.
    #[prop(default)]
    pub total: Prop<Vec<u32>>,
    /// A ticked or segmented ring.
    #[prop(default)]
    pub variant: Prop<ParkingOccupancyVariant>,
}

/// The looks of [`ParkingOccupancy`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ParkingOccupancyVariant {
    /// A ticked ring.
    #[default]
    Ticks,
    /// A segmented ring.
    Segments,
}

/// What a [`ParkingOccupancy`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ParkingOccupancyEvent {
    /// A lot was chosen.
    #[args(lot)]
    Select(u32),
}

/// parking across the city: how full all lots are on a ring, the free spaces in big digits, and each lot with its free spaces.
#[component]
pub fn ParkingOccupancy(props: ParkingOccupancyProps, cx: Scope<ParkingOccupancyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let sum = |v: &Vec<u32>| v.iter().sum::<u32>();
            let lines = move || props.lots.with(|l| (0..l.len()).map(|i| SharedString::from(copy::PO_LINE().replace("{free}", &props.free.with(|f| f.get(i).copied().unwrap_or(0)).to_string()).replace("{total}", &props.total.with(|t| t.get(i).copied().unwrap_or(0)).to_string()))).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::PO_FULL()).value(Prop::bind(move || { let t = props.total.with(sum).max(1) as f64; (t - props.free.with(sum) as f64) / t * 100.0 })).format(copy::PO_FORMAT())
                                .variant(Prop::bind(move || match props.variant.get() { ParkingOccupancyVariant::Ticks => ProgressRingVariant::Ticks, ParkingOccupancyVariant::Segments => ProgressRingVariant::Segments }))
                        )
                        .child(
                            segment_display().label(copy::PO_FREE()).value(Prop::bind(move || SharedString::from(props.free.with(sum).to_string()))).places(5).variant(SegmentDisplayVariant::Led)
                        )
                )
                .child(
                    list().label(copy::PO_LOTS()).items(props.lots).descriptions(Prop::bind(lines)).empty(copy::PO_NONE()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(ParkingOccupancyEvent::Select(*i)))
                )
        })
    })
}
