//! 1414 MaskTool: a mask on the picture: the shape to draw, its feather and opacity, and a chip to turn it over. (compose dd463052)

use ely_nsh_base::{NumberRange, SegmentedControlVariant, Size, SliderVariant, StackVariant, ToggleChipVariant, segmented_control, slider, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MaskTool`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MaskToolProps {
    /// The feather in pixels.
    #[prop(default)]
    pub feather: Prop<f64>,
    /// The opacity, 0 to 100.
    #[prop(default)]
    pub opacity: Prop<f64>,
    /// Outline or solid shape keys.
    #[prop(default)]
    pub variant: Prop<MaskToolVariant>,
}

/// The looks of [`MaskTool`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MaskToolVariant {
    /// Outline shape keys.
    #[default]
    Outline,
    /// Solid shape keys.
    Solid,
}

/// What a [`MaskTool`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MaskToolEvent {
    /// The shape changed: 0 ellipse, 1 rectangle, 2 pen.
    #[args(shape)]
    Shape(u32),
    /// The feather moved.
    #[args(pixels)]
    Feather(f64),
    /// The opacity moved.
    #[args(share)]
    Opacity(f64),
    /// The mask was turned over.
    #[args(on)]
    Invert(bool),
}

/// a mask on the picture: the shape to draw, its feather and opacity, and a chip to turn it over.
#[component]
pub fn MaskTool(props: MaskToolProps, cx: Scope<MaskToolEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::MK_SHAPE()).items(split(copy::MK_SHAPES())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MaskToolVariant::Outline => SegmentedControlVariant::Outline, MaskToolVariant::Solid => SegmentedControlVariant::Solid }))
                        .on_change(move |i: &u32| cx.emit(MaskToolEvent::Shape(*i)))
                )
                .child(
                    slider().label(copy::MK_FEATHER()).format(copy::MK_PIXELS()).value(Prop::bind(move || vec![props.feather.get()])).range(NumberRange::new(0.0, 200.0, 1.0)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(MaskToolEvent::Feather(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    slider().label(copy::MK_OPACITY()).format(copy::MK_PERCENT()).value(Prop::bind(move || vec![props.opacity.get()])).range(NumberRange::new(0.0, 100.0, 1.0)).variant(SliderVariant::Steps).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(MaskToolEvent::Opacity(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    toggle_chip().label(copy::MK_INVERT()).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |v: &bool| cx.emit(MaskToolEvent::Invert(*v)))
                )
        })
    })
}
