//! 1710 VehicleOverview: the car at a glance in the app: its picture, the charge, range and odometer in a strip, and whether it is locked, cooled or guarded. (compose eaaaed5c)

use ely_nsh_base::{ImageVariant, KpiStripVariant, StackVariant, StatusBarVariant, image, kpi_strip, stack, status_bar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VehicleOverview`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VehicleOverviewProps {
    /// The car's picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The car's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Charge, range and odometer, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Locks, climate and sentry, as shown.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// When the car last reported.
    #[prop(default)]
    pub updated: Prop<SharedString>,
    /// A framed or bleeding picture.
    #[prop(default)]
    pub variant: Prop<VehicleOverviewVariant>,
}

/// The looks of [`VehicleOverview`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VehicleOverviewVariant {
    /// A framed picture.
    #[default]
    Frame,
    /// A bleeding picture.
    Bleed,
}

/// the car at a glance in the app: its picture, the charge, range and odometer in a strip, and whether it is locked, cooled or guarded.
#[component]
pub fn VehicleOverview(props: VehicleOverviewProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    image().src(props.src).alt(props.name).caption(props.name).fallback(copy::VO_NO_PICTURE()).ratio(1.78)
                        .variant(Prop::bind(move || match props.variant.get() { VehicleOverviewVariant::Frame => ImageVariant::Frame, VehicleOverviewVariant::Bleed => ImageVariant::Bleed }))
                )
                .child(
                    kpi_strip().label(copy::VO_FIGURES()).items(split(copy::VO_ITEMS())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    status_bar().label(copy::VO_STATUS()).items(split(copy::VO_STATES())).values(props.states).message(props.updated).variant(StatusBarVariant::Bar)
                )
        })
    })
}
