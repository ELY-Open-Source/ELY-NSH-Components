//! 1808 CompassControl: which way the map faces: the heading lit on a ring of lamps, north up or heading up, and a key to turn north up again. (compose f117ead0)

use ely_nsh_base::{ButtonVariant, LedRingVariant, SegmentedControlVariant, Size, StackVariant, button, led_ring, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CompassControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CompassControlProps {
    /// The heading in degrees, 0 to 360.
    #[prop(default)]
    pub heading: Prop<f32>,
    /// 0 north up, 1 heading up.
    #[prop(default)]
    pub mode: Prop<u32>,
    /// Signal or ink lamps.
    #[prop(default)]
    pub variant: Prop<CompassControlVariant>,
}

/// The looks of [`CompassControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CompassControlVariant {
    /// Signal lamps.
    #[default]
    Signal,
    /// Ink lamps.
    Ink,
}

/// What a [`CompassControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CompassControlEvent {
    /// The mode changed.
    #[args(mode)]
    Mode(u32),
    /// North was pressed.
    North,
}

/// which way the map faces: the heading lit on a ring of lamps, north up or heading up, and a key to turn north up again.
#[component]
pub fn CompassControl(props: CompassControlProps, cx: Scope<CompassControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    led_ring().label(copy::CC_LABEL()).modes(split(copy::CC_RING())).value(Prop::bind(move || props.heading.get().rem_euclid(360.0) / 360.0)).mode(0u32).readout(copy::CC_READ())
                        .variant(Prop::bind(move || match props.variant.get() { CompassControlVariant::Signal => LedRingVariant::Signal, CompassControlVariant::Ink => LedRingVariant::Ink }))
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            segmented_control().label(copy::CC_ORIENT()).items(split(copy::CC_MODES())).value(props.mode).variant(SegmentedControlVariant::Outline).size(Size::Small)
                                .on_change(move |i: &u32| cx.emit(CompassControlEvent::Mode(*i)))
                        )
                        .child(
                            button().label(copy::CC_NORTH()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(CompassControlEvent::North))
                        )
                )
        })
    })
}
