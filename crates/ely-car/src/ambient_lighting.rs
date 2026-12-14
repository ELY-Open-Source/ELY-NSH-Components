//! 1669 AmbientLighting: the cabin light: the color from the theme's swatches, the brightness, and a switch to pulse with the music. (compose eaaaed5c)

use ely_nsh_base::{ColorSwatchPickerVariant, NumberRange, Size, StackVariant, color_swatch_picker, slider, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AmbientLighting`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AmbientLightingProps {
    /// The swatch chosen.
    #[prop(default)]
    pub color: Prop<u32>,
    /// The brightness, 0 to 100.
    #[prop(default)]
    pub level: Prop<f64>,
    /// It pulses with the music.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A grid or strip of swatches.
    #[prop(default)]
    pub variant: Prop<AmbientLightingVariant>,
}

/// The looks of [`AmbientLighting`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AmbientLightingVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`AmbientLighting`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AmbientLightingEvent {
    /// Another color was chosen.
    #[args(swatch)]
    Color(u32),
    /// The brightness moved.
    #[args(percent)]
    Level(f64),
    /// The music switch changed.
    #[args(on)]
    Music(bool),
}

/// the cabin light: the color from the theme's swatches, the brightness, and a switch to pulse with the music.
#[component]
pub fn AmbientLighting(props: AmbientLightingProps, cx: Scope<AmbientLightingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    color_swatch_picker().label(copy::AL_COLOR()).names(split(copy::AL_SWATCHES())).value(props.color)
                        .variant(Prop::bind(move || match props.variant.get() { AmbientLightingVariant::Grid => ColorSwatchPickerVariant::Grid, AmbientLightingVariant::Strip => ColorSwatchPickerVariant::Strip }))
                        .on_change(move |i: &u32| cx.emit(AmbientLightingEvent::Color(*i)))
                )
                .child(
                    slider().label(copy::AL_LEVEL()).format(copy::AL_PERCENT()).value(Prop::bind(move || vec![props.level.get()])).range(NumberRange::new(0.0, 100.0, 5.0)).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(AmbientLightingEvent::Level(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    switch().label(copy::AL_MUSIC()).on(copy::AL_ON()).off(copy::AL_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(AmbientLightingEvent::Music(*v)))
                )
        })
    })
}
