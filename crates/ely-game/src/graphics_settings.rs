//! 2096 GraphicsSettings: graphics settings: a quality preset, render scale and field of view on sliders, the effects to turn on, a frame cap, and an apply key. (compose d6285785)

use ely_nsh_base::{ButtonVariant, DropdownMenuVariant, NumberRange, SegmentedControlVariant, button, chip_select, dropdown_menu, form, segmented_control, slider};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GraphicsSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GraphicsSettingsProps {
    /// The preset: 0 low to 3 ultra.
    #[prop(default)]
    pub preset: Prop<u32>,
    /// Render scale, 50 to 100 percent.
    #[prop(default)]
    pub scale: Prop<f64>,
    /// Field of view, in degrees.
    #[prop(default)]
    pub fov: Prop<f64>,
    /// The effects turned on.
    #[prop(default)]
    pub effects: Prop<Vec<SharedString>>,
    /// Outline or solid keys.
    #[prop(default)]
    pub variant: Prop<GraphicsSettingsVariant>,
}

/// The looks of [`GraphicsSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GraphicsSettingsVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`GraphicsSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GraphicsSettingsEvent {
    /// The apply key was pressed.
    Apply,
    /// The preset changed.
    #[args(preset)]
    Preset(u32),
}

/// graphics settings: a quality preset, render scale and field of view on sliders, the effects to turn on, a frame cap, and an apply key.
#[component]
pub fn GraphicsSettings(props: GraphicsSettingsProps, cx: Scope<GraphicsSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::GS_TITLE())
                .child(
                    segmented_control().label(copy::GS_PRESET()).items(split(copy::GS_PRESETS())).value(props.preset)
                        .variant(Prop::bind(move || match props.variant.get() { GraphicsSettingsVariant::Outline => SegmentedControlVariant::Outline, GraphicsSettingsVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(GraphicsSettingsEvent::Preset(*i)))
                )
                .child(
                    slider().label(copy::GS_SCALE()).range(NumberRange::new(50.0, 100.0, 1.0)).format(copy::GS_PERCENT()).value(Prop::bind(move || vec![props.scale.get()]))
                )
                .child(
                    slider().label(copy::GS_FOV()).range(NumberRange::new(60.0, 120.0, 1.0)).format(copy::GS_DEGREES()).value(Prop::bind(move || vec![props.fov.get()]))
                )
                .child(
                    chip_select().label(copy::GS_EFFECTS()).items(split(copy::GS_EFFECT_NAMES())).value(props.effects)
                )
                .child(
                    dropdown_menu().label(copy::GS_CAP()).trigger(copy::GS_CAP()).items(split(copy::GS_CAPS())).checked(copy::GS_CHECKED()).variant(DropdownMenuVariant::Field)
                )
                .child(
                    button().label(copy::GS_APPLY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(GraphicsSettingsEvent::Apply))
                )
        })
    })
}
