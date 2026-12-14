//! 1471 WatermarkSettings: the watermark on review copies: its words, where it sits, how strong it is, and a chip to burn in each viewer's name. (compose dd463052)

use ely_nsh_base::{NumberRange, SegmentedControlVariant, Size, SliderVariant, StackVariant, ToggleChipVariant, segmented_control, slider, stack, text_field, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WatermarkSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WatermarkSettingsProps {
    /// The watermark words.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The strength, 0 to 100.
    #[prop(default)]
    pub opacity: Prop<f64>,
    /// Outline or solid position keys.
    #[prop(default)]
    pub variant: Prop<WatermarkSettingsVariant>,
}

/// The looks of [`WatermarkSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WatermarkSettingsVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`WatermarkSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WatermarkSettingsEvent {
    /// The words changed.
    #[args(text)]
    Text(String),
    /// The place changed: 0 top left, 1 top right, 2 center, 3 bottom left, 4 bottom right.
    #[args(place)]
    Position(u32),
    /// The strength moved.
    #[args(share)]
    Opacity(f64),
    /// Burning in the viewer was switched.
    #[args(on)]
    Viewer(bool),
}

/// the watermark on review copies: its words, where it sits, how strong it is, and a chip to burn in each viewer's name.
#[component]
pub fn WatermarkSettings(props: WatermarkSettingsProps, cx: Scope<WatermarkSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::WM_TEXT()).value(props.text).placeholder(copy::WM_PLACEHOLDER()).size(Size::Small).on_change(move |t: &String| cx.emit(WatermarkSettingsEvent::Text(t.clone())))
                )
                .child(
                    segmented_control().label(copy::WM_POSITION()).items(split(copy::WM_PLACES())).value(4).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { WatermarkSettingsVariant::Outline => SegmentedControlVariant::Outline, WatermarkSettingsVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(WatermarkSettingsEvent::Position(*i)))
                )
                .child(
                    slider().label(copy::WM_OPACITY()).format(copy::WM_PERCENT()).value(Prop::bind(move || vec![props.opacity.get()])).range(NumberRange::new(5.0, 100.0, 5.0)).variant(SliderVariant::Steps).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(WatermarkSettingsEvent::Opacity(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    toggle_chip().label(copy::WM_VIEWER()).variant(ToggleChipVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(WatermarkSettingsEvent::Viewer(*v)))
                )
        })
    })
}
