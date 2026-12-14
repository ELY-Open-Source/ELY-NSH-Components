//! 2188 ValveControl: a valve's faceplate: its tag, an open or close command, the position to drive it to, and the limit switches lit at the ends. (compose 0b56c0d9)

use ely_nsh_base::{HeadingVariant, LedIndicatorVariant, NumberRange, RockerSwitchVariant, Size, StackVariant, heading, led_indicator, rocker_switch, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ValveControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ValveControlProps {
    /// The valve tag.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// Opening, 0 to 100 percent.
    #[prop(default)]
    pub position: Prop<f64>,
    /// Whether an interlock holds it.
    #[prop(default)]
    pub locked: Prop<bool>,
    /// Accent or ink switch.
    #[prop(default)]
    pub variant: Prop<ValveControlVariant>,
}

/// The looks of [`ValveControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ValveControlVariant {
    /// An accent switch.
    #[default]
    Accent,
    /// An ink switch.
    Ink,
}

/// What a [`ValveControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ValveControlEvent {
    /// Open or close was commanded.
    #[args(open)]
    Command(bool),
    /// A position was set.
    #[args(position)]
    Position(f64),
}

/// a valve's faceplate: its tag, an open or close command, the position to drive it to, and the limit switches lit at the ends.
#[component]
pub fn ValveControl(props: ValveControlProps, cx: Scope<ValveControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.tag).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(if props.locked.get() { copy::VC_LOCKED() } else { SharedString::default() })))
                )
                .child(
                    rocker_switch().label(copy::VC_COMMAND()).on(copy::VC_OPEN()).off(copy::VC_CLOSE()).checked(Prop::bind(move || props.position.get() > 0.0)).disabled(props.locked)
                        .variant(Prop::bind(move || match props.variant.get() { ValveControlVariant::Accent => RockerSwitchVariant::Accent, ValveControlVariant::Ink => RockerSwitchVariant::Ink }))
                        .on_change(move |v: &bool| cx.emit(ValveControlEvent::Command(*v)))
                )
                .child(
                    slider().label(copy::VC_POSITION()).range(NumberRange::new(0.0, 100.0, 1.0)).format(copy::VC_PERCENT()).value(Prop::bind(move || vec![props.position.get()])).disabled(props.locked)
                        .on_change(move |v: &Vec<f64>| if let Some(p) = v.first() { cx.emit(ValveControlEvent::Position(*p)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            led_indicator().label(copy::VC_OPENED()).lit(Prop::bind(move || props.position.get() >= 100.0)).on(copy::VC_LIMIT()).off("").variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                        .child(
                            led_indicator().label(copy::VC_CLOSED()).lit(Prop::bind(move || props.position.get() <= 0.0)).on(copy::VC_LIMIT()).off("").variant(LedIndicatorVariant::Signal).size(Size::Small)
                        )
                )
        })
    })
}
