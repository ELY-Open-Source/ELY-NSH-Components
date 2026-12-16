//! 2269 GasDetection: gas detectors in an area: each gas's level as a meter with alarm zones, the readings with units, and a lamp when any is in alarm. (compose 247baaca)

use ely_nsh_base::{HeadingVariant, LedIndicatorVariant, PeakMeterVariant, StackVariant, heading, kpi_strip, led_indicator, peak_meter, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GasDetection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GasDetectionProps {
    /// The area.
    #[prop(default)]
    pub area: Prop<SharedString>,
    /// Each gas.
    #[prop(default)]
    pub gases: Prop<Vec<SharedString>>,
    /// Each gas's level as a share of its alarm range, 0 to 1.
    #[prop(default)]
    pub levels: Prop<Vec<f32>>,
    /// Each gas's reading with its unit.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// Zones or mono.
    #[prop(default)]
    pub variant: Prop<GasDetectionVariant>,
}

/// The looks of [`GasDetection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GasDetectionVariant {
    /// Zones.
    #[default]
    Zones,
    /// Mono.
    Mono,
}

/// What a [`GasDetection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GasDetectionEvent {
    /// The peaks were reset.
    Reset,
}

/// gas detectors in an area: each gas's level as a meter with alarm zones, the readings with units, and a lamp when any is in alarm.
#[component]
pub fn GasDetection(props: GasDetectionProps, cx: Scope<GasDetectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.area).variant(HeadingVariant::Section)
                        )
                        .child(
                            led_indicator().label(copy::GD_ALARM()).lit(Prop::bind(move || props.levels.with(|l| l.iter().any(|v| *v >= 0.5)))).on(copy::GD_ON()).off(copy::GD_OFF()).variant(LedIndicatorVariant::Accent)
                        )
                )
                .child(
                    peak_meter().label(copy::GD_TITLE()).channels(props.gases).values(props.levels).labels(split(copy::GD_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { GasDetectionVariant::Zones => PeakMeterVariant::Zones, GasDetectionVariant::Mono => PeakMeterVariant::Mono }))
                        .on_reset(move || cx.emit(GasDetectionEvent::Reset))
                )
                .child(
                    kpi_strip().label(copy::GD_READINGS()).items(props.gases).values(props.readings)
                )
        })
    })
}
