//! 1434 ColorLabels: a clip's color label: the swatches with their meaning, the label chosen, and a chip to show only clips with it. (compose dd463052)

use ely_nsh_base::{ColorSwatchPickerVariant, Size, StackVariant, TextVariant, ToggleChipVariant, color_swatch_picker, stack, text, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ColorLabels`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ColorLabelsProps {
    /// What each swatch means, in swatch order.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The swatch chosen.
    #[prop(default)]
    pub chosen: Prop<u32>,
    /// A grid or strip.
    #[prop(default)]
    pub variant: Prop<ColorLabelsVariant>,
}

/// The looks of [`ColorLabels`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ColorLabelsVariant {
    /// A grid.
    #[default]
    Grid,
    /// A strip.
    Strip,
}

/// What a [`ColorLabels`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorLabelsEvent {
    /// Another label was chosen.
    #[args(swatch)]
    Label(u32),
    /// Showing only this label was switched.
    #[args(on)]
    Filter(bool),
}

/// a clip's color label: the swatches with their meaning, the label chosen, and a chip to show only clips with it.
#[component]
pub fn ColorLabels(props: ColorLabelsProps, cx: Scope<ColorLabelsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let chosen = signal(props.chosen.get_untracked());
            effect(move || chosen.set(props.chosen.get()));
            stack().variant(StackVariant::Column)
                .child(
                    color_swatch_picker().label(copy::CL_LABEL()).names(props.names).value(Prop::bind(move || chosen.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ColorLabelsVariant::Grid => ColorSwatchPickerVariant::Grid, ColorLabelsVariant::Strip => ColorSwatchPickerVariant::Strip }))
                        .on_change(move |i: &u32| { chosen.set(*i); cx.emit(ColorLabelsEvent::Label(*i)) })
                )
                .child(
                    text().variant(TextVariant::Body).text(Prop::bind(move || props.names.with(|n| n.get(chosen.get() as usize).cloned().unwrap_or_default())))
                )
                .child(
                    toggle_chip().label(copy::CL_FILTER()).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(ColorLabelsEvent::Filter(*v)))
                )
        })
    })
}
