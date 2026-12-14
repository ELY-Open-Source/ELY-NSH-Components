//! 0781 DeliveryNavigation: turn-by-turn to the next stop: the next turn scrolling on a dot display, the distance to it, the stop's address and window, and keys to call or mark arrival. (compose ad5a89da)

use ely_nsh_base::{ButtonGroupVariant, DotMatrixDisplayVariant, PanelVariant, SegmentDisplayVariant, button_group, dot_matrix_display, panel, segment_display};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeliveryNavigation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeliveryNavigationProps {
    /// The turns ahead, next first.
    #[prop(default)]
    pub turns: Prop<Vec<SharedString>>,
    /// Metres to the next turn.
    #[prop(default)]
    pub distance: Prop<SharedString>,
    /// The stop's address.
    #[prop(default)]
    pub stop: Prop<SharedString>,
    /// The delivery window.
    #[prop(default)]
    pub window: Prop<SharedString>,
    /// Ink or paper display.
    #[prop(default)]
    pub variant: Prop<DeliveryNavigationVariant>,
}

/// The looks of [`DeliveryNavigation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeliveryNavigationVariant {
    /// An ink display.
    #[default]
    Ink,
    /// A paper display.
    Paper,
}

/// What a [`DeliveryNavigation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeliveryNavigationEvent {
    /// Calling the recipient was asked for.
    Call,
    /// Arrival was marked.
    Arrived,
}

/// turn-by-turn to the next stop: the next turn scrolling on a dot display, the distance to it, the stop's address and window, and keys to call or mark arrival.
#[component]
pub fn DeliveryNavigation(props: DeliveryNavigationProps, cx: Scope<DeliveryNavigationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.stop).meta(props.window).variant(PanelVariant::Ink)
                .child(
                    dot_matrix_display().label(copy::DN_TURN()).messages(props.turns).value(0)
                        .variant(Prop::bind(move || match props.variant.get() { DeliveryNavigationVariant::Ink => DotMatrixDisplayVariant::Ink, DeliveryNavigationVariant::Paper => DotMatrixDisplayVariant::Paper }))
                )
                .child(
                    segment_display().label(copy::DN_DISTANCE()).value(props.distance).unit(copy::DN_METRES()).places(4).variant(SegmentDisplayVariant::Led)
                )
                .child(
                    button_group().label(copy::DN_ACTIONS()).items(split(copy::DN_ACTION_NAMES())).variant(ButtonGroupVariant::Primary)
                        .on_press(move |i: &u32| cx.emit(if *i == 0 { DeliveryNavigationEvent::Call } else { DeliveryNavigationEvent::Arrived }))
                )
        })
    })
}
