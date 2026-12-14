//! 1376 CrossfadeSetting: blending one track into the next: a switch to turn it on, the blend length in seconds, and the blend curve. (compose 39f40aa2)

use ely_nsh_base::{NumberRange, Size, SliderVariant, StackVariant, segmented_control, slider, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CrossfadeSetting`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CrossfadeSettingProps {
    /// Crossfade is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The blend length, 0 to 12.
    #[prop(default)]
    pub seconds: Prop<f64>,
    /// The curve: 0 equal power, 1 linear.
    #[prop(default)]
    pub curve: Prop<u32>,
    /// Bar or step slider.
    #[prop(default)]
    pub variant: Prop<CrossfadeSettingVariant>,
}

/// The looks of [`CrossfadeSetting`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CrossfadeSettingVariant {
    /// A bar slider.
    #[default]
    Bar,
    /// A step slider.
    Steps,
}

/// What a [`CrossfadeSetting`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CrossfadeSettingEvent {
    /// Crossfade was switched.
    #[args(on)]
    Enable(bool),
    /// The length moved.
    #[args(seconds)]
    Seconds(f64),
    /// Another curve was chosen.
    #[args(curve)]
    Curve(u32),
}

/// blending one track into the next: a switch to turn it on, the blend length in seconds, and the blend curve.
#[component]
pub fn CrossfadeSetting(props: CrossfadeSettingProps, cx: Scope<CrossfadeSettingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let on = signal(props.checked.get_untracked());
            effect(move || on.set(props.checked.get()));
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::XF_LABEL()).hint(copy::XF_HINT()).on(copy::XF_ON()).off(copy::XF_OFF()).checked(Prop::bind(move || on.get())).on_change(move |v: &bool| { on.set(*v); cx.emit(CrossfadeSettingEvent::Enable(*v)) })
                )
                .child(
                    slider().label(copy::XF_LENGTH()).format(copy::XF_SECONDS()).value(Prop::bind(move || vec![props.seconds.get()])).range(NumberRange::new(0.0, 12.0, 1.0)).disabled(Prop::bind(move || !on.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { CrossfadeSettingVariant::Bar => SliderVariant::Bar, CrossfadeSettingVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| cx.emit(CrossfadeSettingEvent::Seconds(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    segmented_control().label(copy::XF_CURVE()).items(split(copy::XF_CURVES())).value(props.curve).disabled(Prop::bind(move || !on.get())).size(Size::Small).on_change(move |i: &u32| cx.emit(CrossfadeSettingEvent::Curve(*i)))
                )
        })
    })
}
