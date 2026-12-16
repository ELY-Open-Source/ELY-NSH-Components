//! 1753 VehicleRealtime: a bus or train live: a LIVE tag, how far it is between stops, the next stop, the time to arrive, and how full it is. (compose cd2e5442)

use ely_nsh_base::{BadgeVariant, CountdownVariant, LedBarVariant, PanelVariant, ProgressBarVariant, StackVariant, badge, countdown, led_bar, panel, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VehicleRealtime`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VehicleRealtimeProps {
    /// How far to the next stop, 0 to 100.
    #[prop(default)]
    pub progress: Prop<f64>,
    /// The next stop.
    #[prop(default)]
    pub next: Prop<SharedString>,
    /// When it reaches the user's stop, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub arrives: Prop<f64>,
    /// How full it is, 0 to 1.
    #[prop(default)]
    pub full: Prop<f32>,
    /// Filled or cell progress.
    #[prop(default)]
    pub variant: Prop<VehicleRealtimeVariant>,
}

/// The looks of [`VehicleRealtime`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VehicleRealtimeVariant {
    /// A filled bar.
    #[default]
    Fill,
    /// A bar of cells.
    Cells,
}

/// a bus or train live: a LIVE tag, how far it is between stops, the next stop, the time to arrive, and how full it is.
#[component]
pub fn VehicleRealtime(props: VehicleRealtimeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::VR_TITLE()).meta(props.next).variant(PanelVariant::Ink)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(copy::VR_LIVE()).variant(BadgeVariant::Live)
                        )
                        .child(
                            countdown().label(copy::VR_DUE()).target(props.arrives).units(split(copy::VR_UNITS())).done(copy::VR_HERE()).variant(CountdownVariant::Inline)
                        )
                )
                .child(
                    progress_bar().label(copy::VR_TO_NEXT()).value(props.progress).format(copy::VR_PERCENT())
                        .variant(Prop::bind(move || match props.variant.get() { VehicleRealtimeVariant::Fill => ProgressBarVariant::Fill, VehicleRealtimeVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    led_bar().label(copy::VR_FULL()).value(props.full).readout(copy::VR_FULL_READ()).segments(10u32).variant(LedBarVariant::Block)
                )
        })
    })
}
