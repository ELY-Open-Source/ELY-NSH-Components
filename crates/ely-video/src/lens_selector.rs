//! 1458 LensSelector: the lens in use: keys for each lens, its focal length, and the zoom to drag between them. (compose dd463052)

use ely_nsh_base::{MonoReadoutVariant, NumberRange, SegmentedControlVariant, Size, SliderVariant, StackVariant, mono_readout, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LensSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LensSelectorProps {
    /// The lenses, wide first.
    #[prop(default)]
    pub lenses: Prop<Vec<SharedString>>,
    /// The focal length in millimetres.
    #[prop(default)]
    pub focal: Prop<f64>,
    /// Solid or outline keys.
    #[prop(default)]
    pub variant: Prop<LensSelectorVariant>,
}

/// The looks of [`LensSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LensSelectorVariant {
    /// Solid keys.
    #[default]
    Solid,
    /// Outline keys.
    Outline,
}

/// What a [`LensSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LensSelectorEvent {
    /// Another lens was chosen.
    #[args(lens)]
    Lens(u32),
    /// The zoom moved.
    #[args(zoom)]
    Zoom(f64),
}

/// the lens in use: keys for each lens, its focal length, and the zoom to drag between them.
#[component]
pub fn LensSelector(props: LensSelectorProps, cx: Scope<LensSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::LS_LENS()).items(props.lenses).value(1).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { LensSelectorVariant::Solid => SegmentedControlVariant::Solid, LensSelectorVariant::Outline => SegmentedControlVariant::Outline }))
                        .on_change(move |i: &u32| cx.emit(LensSelectorEvent::Lens(*i)))
                )
                .child(
                    mono_readout().label(copy::LS_FOCAL()).value(Prop::bind(move || SharedString::from(format!("{:.0}", props.focal.get())))).unit(copy::LS_MM()).places(4).variant(MonoReadoutVariant::Lcd).size(Size::Small)
                )
                .child(
                    slider().label(copy::LS_ZOOM()).format(copy::LS_TIMES()).value(vec![1.0]).range(NumberRange::new(0.5, 10.0, 0.1)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(LensSelectorEvent::Zoom(v.first().copied().unwrap_or(1.0))))
                )
        })
    })
}
