//! 1503 ColorTempSlider: a light's white from warm to cool: the color temperature to drag, and keys for warm, neutral and daylight. (compose 7fde77d6)

use ely_nsh_base::{NumberRange, SegmentedControlVariant, Size, SliderVariant, StackVariant, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ColorTempSlider`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ColorTempSliderProps {
    /// The color temperature in kelvin, 2700 to 6500.
    #[prop(default)]
    pub kelvin: Prop<f64>,
    /// Outline or solid preset keys.
    #[prop(default)]
    pub variant: Prop<ColorTempSliderVariant>,
}

/// The looks of [`ColorTempSlider`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ColorTempSliderVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`ColorTempSlider`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorTempSliderEvent {
    /// The color temperature changed.
    #[args(kelvin)]
    Change(f64),
}

/// a light's white from warm to cool: the color temperature to drag, and keys for warm, neutral and daylight.
#[component]
pub fn ColorTempSlider(props: ColorTempSliderProps, cx: Scope<ColorTempSliderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            const PRESETS: [f64; 3] = [2700.0, 4000.0, 6500.0];
            let kelvin = signal(props.kelvin.get_untracked());
            effect(move || kelvin.set(props.kelvin.get()));
            stack().variant(StackVariant::Column)
                .child(
                    slider().label(copy::CT_LABEL()).format(copy::CT_KELVIN()).value(Prop::bind(move || vec![kelvin.get()])).range(NumberRange::new(2700.0, 6500.0, 100.0)).variant(SliderVariant::Bar)
                        .on_change(move |v: &Vec<f64>| { let k = v.first().copied().unwrap_or(2700.0); kelvin.set(k); cx.emit(ColorTempSliderEvent::Change(k)) })
                )
                .child(
                    segmented_control().label(copy::CT_PRESET()).items(split(copy::CT_PRESETS())).value(Prop::bind(move || PRESETS.iter().position(|p| *p == kelvin.get()).map_or(u32::MAX, |i| i as u32))).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ColorTempSliderVariant::Outline => SegmentedControlVariant::Outline, ColorTempSliderVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| { let k = PRESETS[*i as usize]; kelvin.set(k); cx.emit(ColorTempSliderEvent::Change(k)) })
                )
        })
    })
}
