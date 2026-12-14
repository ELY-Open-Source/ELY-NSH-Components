//! 1451 FocusPeaking: focus peaking: a switch to show it, the color of the edges, and how keen it is. (compose dd463052)

use ely_nsh_base::{ColorSwatchPickerVariant, Size, StackVariant, SwitchVariant, color_swatch_picker, segmented_control, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FocusPeaking`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FocusPeakingProps {
    /// Peaking shows.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The edge color swatch.
    #[prop(default)]
    pub color: Prop<u32>,
    /// Fill or dot switch.
    #[prop(default)]
    pub variant: Prop<FocusPeakingVariant>,
}

/// The looks of [`FocusPeaking`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FocusPeakingVariant {
    /// A filled switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`FocusPeaking`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FocusPeakingEvent {
    /// Peaking was switched.
    #[args(on)]
    Show(bool),
    /// The edge color changed.
    #[args(swatch)]
    Color(u32),
    /// The sensitivity changed: 0 low, 1 mid, 2 high.
    #[args(level)]
    Level(u32),
}

/// focus peaking: a switch to show it, the color of the edges, and how keen it is.
#[component]
pub fn FocusPeaking(props: FocusPeakingProps, cx: Scope<FocusPeakingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::FP_SHOW()).hint(copy::FP_HINT()).on(copy::FP_ON()).off(copy::FP_OFF()).checked(props.checked).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { FocusPeakingVariant::Fill => SwitchVariant::Fill, FocusPeakingVariant::Dot => SwitchVariant::Dot }))
                        .on_change(move |v: &bool| cx.emit(FocusPeakingEvent::Show(*v)))
                )
                .child(
                    color_swatch_picker().label(copy::FP_COLOR()).names(split(copy::FP_SWATCHES())).value(props.color).variant(ColorSwatchPickerVariant::Strip).size(Size::Small).on_change(move |i: &u32| cx.emit(FocusPeakingEvent::Color(*i)))
                )
                .child(
                    segmented_control().label(copy::FP_LEVEL()).items(split(copy::FP_LEVELS())).value(1).size(Size::Small).on_change(move |i: &u32| cx.emit(FocusPeakingEvent::Level(*i)))
                )
        })
    })
}
