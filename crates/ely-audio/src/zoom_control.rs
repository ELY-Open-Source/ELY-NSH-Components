//! 1284 ZoomControl: the timeline's zoom: out and in keys around a slider, the zoom as a percentage, and a key to fit the whole song. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, IconButtonVariant, IconGlyph, NumberRange, Size, SliderVariant, StackVariant, button, icon_button, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ZoomControl`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ZoomControlProps {
    /// The zoom in percent.
    #[prop(default)]
    pub value: Prop<f64>,
    /// The widest view in percent.
    #[prop(default)]
    pub min: Prop<f64>,
    /// The closest view in percent.
    #[prop(default)]
    pub max: Prop<f64>,
    /// Bar or stepped slider.
    #[prop(default)]
    pub variant: Prop<ZoomControlVariant>,
}

/// The looks of [`ZoomControl`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ZoomControlVariant {
    /// A bar slider.
    #[default]
    Bar,
    /// A stepped slider.
    Steps,
}

/// What a [`ZoomControl`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ZoomControlEvent {
    /// The zoom changed.
    #[args(percent)]
    Change(f64),
    /// Fit was pressed.
    Fit,
}

/// the timeline's zoom: out and in keys around a slider, the zoom as a percentage, and a key to fit the whole song.
#[component]
pub fn ZoomControl(props: ZoomControlProps, cx: Scope<ZoomControlEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let zoom = signal(props.value.get_untracked());
            effect(move || zoom.set(props.value.get()));
            let set = move |v: f64| { let v = v.clamp(props.min.get(), props.max.get()); zoom.set(v); cx.emit(ZoomControlEvent::Change(v)) };
            stack().variant(StackVariant::Row)
                .child(
                    icon_button().glyph(IconGlyph::Minus).label(copy::ZC_OUT()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || set(zoom.get() / 2.0))
                )
                .child(
                    slider().label(copy::ZC_ZOOM()).format(copy::ZC_VALUE()).value(Prop::bind(move || vec![zoom.get()])).range(Prop::bind(move || NumberRange::new(props.min.get(), props.max.get(), 1.0))).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ZoomControlVariant::Bar => SliderVariant::Bar, ZoomControlVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| set(v.first().copied().unwrap_or(100.0)))
                )
                .child(
                    icon_button().glyph(IconGlyph::Plus).label(copy::ZC_IN()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || set(zoom.get() * 2.0))
                )
                .child(
                    button().label(copy::ZC_FIT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ZoomControlEvent::Fit))
                )
        })
    })
}
