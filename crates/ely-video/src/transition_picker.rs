//! 1395 TransitionPicker: the transitions to put on a cut as cards with their kind, the length to drag, and where it sits on the cut. (compose dd463052)

use ely_nsh_base::{CardGridVariant, NumberRange, Size, SliderVariant, StackVariant, card_grid, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransitionPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransitionPickerProps {
    /// The transitions.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// A line under each, its kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// The length in seconds.
    #[prop(default)]
    pub seconds: Prop<f64>,
    /// A grid or masonry of cards.
    #[prop(default)]
    pub variant: Prop<TransitionPickerVariant>,
}

/// The looks of [`TransitionPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransitionPickerVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`TransitionPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransitionPickerEvent {
    /// A transition was chosen.
    #[args(transition)]
    Select(u32),
    /// The length moved.
    #[args(seconds)]
    Length(f64),
    /// It moved: 0 before, 1 centered, 2 after the cut.
    #[args(place)]
    Align(u32),
}

/// the transitions to put on a cut as cards with their kind, the length to drag, and where it sits on the cut.
#[component]
pub fn TransitionPicker(props: TransitionPickerProps, cx: Scope<TransitionPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    card_grid().label(copy::TP_LABEL()).titles(props.names).meta(props.kinds)
                        .variant(Prop::bind(move || match props.variant.get() { TransitionPickerVariant::Grid => CardGridVariant::Grid, TransitionPickerVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(TransitionPickerEvent::Select(*i)))
                )
                .child(
                    slider().label(copy::TP_LENGTH()).format(copy::TP_SECONDS()).value(Prop::bind(move || vec![props.seconds.get()])).range(NumberRange::new(0.1, 5.0, 0.1)).variant(SliderVariant::Bar).size(Size::Small)
                        .on_change(move |v: &Vec<f64>| cx.emit(TransitionPickerEvent::Length(v.first().copied().unwrap_or(0.0))))
                )
                .child(
                    segmented_control().label(copy::TP_ALIGN()).items(split(copy::TP_PLACES())).value(1).size(Size::Small).on_change(move |i: &u32| cx.emit(TransitionPickerEvent::Align(*i)))
                )
        })
    })
}
