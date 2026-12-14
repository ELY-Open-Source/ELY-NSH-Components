//! 1678 SunroofControl: the sunroof: closed, tilted, vented or open, and how far the shade is drawn. (compose eaaaed5c)

use ely_nsh_base::{NumberRange, PanelVariant, SegmentedControlVariant, SliderVariant, panel, segmented_control, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SunroofControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SunroofControlProps {
    /// 0 closed, 1 tilt, 2 vent, 3 open.
    #[prop(default)]
    pub position: Prop<u32>,
    /// The shade drawn, 0 to 100.
    #[prop(default)]
    pub shade: Prop<f64>,
    /// Outline or solid keys.
    #[prop(default)]
    pub variant: Prop<SunroofControlVariant>,
}

/// The looks of [`SunroofControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SunroofControlVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`SunroofControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SunroofControlEvent {
    /// Another position was chosen.
    #[args(position)]
    Position(u32),
    /// The shade moved.
    #[args(percent)]
    Shade(f64),
}

/// the sunroof: closed, tilted, vented or open, and how far the shade is drawn.
#[component]
pub fn SunroofControl(props: SunroofControlProps, cx: Scope<SunroofControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::SR_TITLE()).variant(PanelVariant::Inset)
                .child(
                    segmented_control().label(copy::SR_ROOF()).items(split(copy::SR_POSITIONS())).value(props.position)
                        .variant(Prop::bind(move || match props.variant.get() { SunroofControlVariant::Outline => SegmentedControlVariant::Outline, SunroofControlVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(SunroofControlEvent::Position(*i)))
                )
                .child(
                    slider().label(copy::SR_SHADE()).format(copy::SR_PERCENT()).value(Prop::bind(move || vec![props.shade.get()])).range(NumberRange::new(0.0, 100.0, 10.0)).variant(SliderVariant::Steps)
                        .on_change(move |v: &Vec<f64>| cx.emit(SunroofControlEvent::Shade(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
