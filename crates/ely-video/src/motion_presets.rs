//! 1419 MotionPresets: ready-made moves for a clip as cards with what each does, and how long the move takes. (compose dd463052)

use ely_nsh_base::{NumberRange, RadioGroupVariant, Size, StackVariant, radio_group, scrubbable_number, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MotionPresets`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MotionPresetsProps {
    /// The moves.
    #[prop(default)]
    pub presets: Prop<Vec<SharedString>>,
    /// A line under each, what it does.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// How long the move takes.
    #[prop(default)]
    pub seconds: Prop<f64>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<MotionPresetsVariant>,
}

/// The looks of [`MotionPresets`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MotionPresetsVariant {
    /// Cards.
    #[default]
    Card,
    /// A list.
    List,
}

/// What a [`MotionPresets`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MotionPresetsEvent {
    /// A move was chosen.
    #[args(preset)]
    Preset(u32),
    /// The length moved.
    #[args(seconds)]
    Seconds(f64),
}

/// ready-made moves for a clip as cards with what each does, and how long the move takes.
#[component]
pub fn MotionPresets(props: MotionPresetsProps, cx: Scope<MotionPresetsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::MP_PRESETS()).items(props.presets).hints(props.hints).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { MotionPresetsVariant::Card => RadioGroupVariant::Card, MotionPresetsVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| cx.emit(MotionPresetsEvent::Preset(*i)))
                )
                .child(
                    scrubbable_number().label(copy::MP_LENGTH()).format(copy::MP_SECONDS()).value(props.seconds).range(NumberRange::new(0.2, 10.0, 0.1)).size(Size::Small).on_change(move |v: &f64| cx.emit(MotionPresetsEvent::Seconds(*v)))
                )
        })
    })
}
