//! 1504 RgbLightPicker: a color light: the color to pick, and its brightness. (compose 7fde77d6)

use ely_nsh_base::{ColorPickerVariant, NumberRange, Size, SliderVariant, StackVariant, color_picker, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RgbLightPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RgbLightPickerProps {
    /// The color, as #rrggbb.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The brightness, 1 to 100.
    #[prop(default)]
    pub level: Prop<f64>,
    /// A full or compact picker.
    #[prop(default)]
    pub variant: Prop<RgbLightPickerVariant>,
}

/// The looks of [`RgbLightPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RgbLightPickerVariant {
    /// A full picker.
    #[default]
    Panel,
    /// A compact picker.
    Compact,
}

/// What a [`RgbLightPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RgbLightPickerEvent {
    /// The color changed.
    #[args(color)]
    Change(String),
    /// The brightness moved.
    #[args(percent)]
    Level(f64),
}

/// a color light: the color to pick, and its brightness.
#[component]
pub fn RgbLightPicker(props: RgbLightPickerProps, cx: Scope<RgbLightPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    color_picker().label(copy::RG_LABEL()).value(props.value).labels(split(copy::RG_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { RgbLightPickerVariant::Panel => ColorPickerVariant::Panel, RgbLightPickerVariant::Compact => ColorPickerVariant::Compact }))
                        .on_change(move |c: &String| cx.emit(RgbLightPickerEvent::Change(c.clone())))
                )
                .child(
                    slider().label(copy::RG_LEVEL()).format(copy::RG_PERCENT()).value(Prop::bind(move || vec![props.level.get()])).range(NumberRange::new(1.0, 100.0, 1.0)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(RgbLightPickerEvent::Level(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
