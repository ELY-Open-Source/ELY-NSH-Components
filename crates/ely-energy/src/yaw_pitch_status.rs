//! 2333 YawPitchStatus: yaw and pitch: a knob to set the nacelle's heading, a lamp while it is misaligned with the wind, and each blade's pitch on a dial. (compose df1b3680)

use ely_nsh_base::{KnobVariant, LedIndicatorVariant, Size, StackVariant, analog_gauge, knob, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`YawPitchStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct YawPitchStatusProps {
    /// The nacelle's heading, in degrees.
    #[prop(default)]
    pub yaw: Prop<f32>,
    /// The wind direction, in degrees.
    #[prop(default)]
    pub wind: Prop<f32>,
    /// Each blade's pitch, in degrees.
    #[prop(default)]
    pub pitch: Prop<Vec<f32>>,
    /// Outline or inverse.
    #[prop(default)]
    pub variant: Prop<YawPitchStatusVariant>,
}

/// The looks of [`YawPitchStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum YawPitchStatusVariant {
    /// Outline.
    #[default]
    Outline,
    /// Inverse.
    Inverse,
}

/// What a [`YawPitchStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum YawPitchStatusEvent {
    /// The heading was set.
    #[args(heading)]
    Yaw(f32),
}

/// yaw and pitch: a knob to set the nacelle's heading, a lamp while it is misaligned with the wind, and each blade's pitch on a dial.
#[component]
pub fn YawPitchStatus(props: YawPitchStatusProps, cx: Scope<YawPitchStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let off = move || { let d = (props.yaw.get() - props.wind.get()).rem_euclid(360.0); d.min(360.0 - d) > 8.0 };
            let blades = dynamic(move || stack().variant(StackVariant::Row).children(split(copy::YP_BLADES()).into_iter().enumerate().map(move |(i, b)|
              analog_gauge().label(b).value(props.pitch.with(|p| p.get(i).copied().unwrap_or(0.0))).min(-5.0).max(90.0).labels(split(copy::YP_GAUGE())).size(Size::Small).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            knob().value(props.yaw).min(0.0).max(360.0).step(1.0).label(copy::YP_YAW())
                                .variant(Prop::bind(move || match props.variant.get() { YawPitchStatusVariant::Outline => KnobVariant::Outline, YawPitchStatusVariant::Inverse => KnobVariant::Inverse }))
                                .on_change(move |v: &f32| cx.emit(YawPitchStatusEvent::Yaw(*v)))
                        )
                        .child(
                            led_indicator().label(copy::YP_ALIGN()).lit(Prop::bind(off)).on(copy::YP_OFF()).off(copy::YP_ON()).variant(LedIndicatorVariant::Accent)
                        )
                )
                .child(
                    blades
                )
        })
    })
}
