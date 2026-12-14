//! 1452 ZebraOverlay: zebra stripes over bright areas: a rocker to show them, the level they start at, and a lamp while any area is over. (compose dd463052)

use ely_nsh_base::{LedIndicatorVariant, NumberFieldVariant, NumberRange, RockerSwitchVariant, Size, StackVariant, led_indicator, number_field, rocker_switch, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ZebraOverlay`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ZebraOverlayProps {
    /// The zebras show.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The level they start at, in percent.
    #[prop(default)]
    pub level: Prop<f64>,
    /// Some area is over the level.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// Accent or ink rocker.
    #[prop(default)]
    pub variant: Prop<ZebraOverlayVariant>,
}

/// The looks of [`ZebraOverlay`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ZebraOverlayVariant {
    /// An accent rocker.
    #[default]
    Accent,
    /// An ink rocker.
    Ink,
}

/// What a [`ZebraOverlay`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ZebraOverlayEvent {
    /// The zebras were switched.
    #[args(on)]
    Show(bool),
    /// The level changed.
    #[args(percent)]
    Level(f64),
}

/// zebra stripes over bright areas: a rocker to show them, the level they start at, and a lamp while any area is over.
#[component]
pub fn ZebraOverlay(props: ZebraOverlayProps, cx: Scope<ZebraOverlayEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    rocker_switch().label(copy::ZB_SHOW()).on(copy::ZB_ON()).off(copy::ZB_OFF()).checked(props.checked).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ZebraOverlayVariant::Accent => RockerSwitchVariant::Accent, ZebraOverlayVariant::Ink => RockerSwitchVariant::Ink }))
                        .on_change(move |v: &bool| cx.emit(ZebraOverlayEvent::Show(*v)))
                )
                .child(
                    number_field().label(copy::ZB_LEVEL()).value(props.level).range(NumberRange::new(50.0, 109.0, 1.0)).variant(NumberFieldVariant::Percent).size(Size::Small).on_change(move |v: &f64| cx.emit(ZebraOverlayEvent::Level(*v)))
                )
                .child(
                    led_indicator().label(copy::ZB_OVER()).lit(props.lit).on(copy::ZB_LIT()).off(copy::ZB_DARK()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                )
        })
    })
}
