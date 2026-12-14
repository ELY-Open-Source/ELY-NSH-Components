//! 0682 FlashDealStrip: today's deals run along a dot-matrix strip one after another, the time left beside it, a key opening the deal on show. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CountdownVariant, DotMatrixDisplayVariant, Size, StackVariant, button, countdown, dot_matrix_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FlashDealStrip`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlashDealStripProps {
    /// The deals, upper case.
    #[prop(default)]
    pub deals: Prop<Vec<SharedString>>,
    /// When the deals end, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// Ink or paper dots.
    #[prop(default)]
    pub variant: Prop<FlashDealStripVariant>,
}

/// The looks of [`FlashDealStrip`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlashDealStripVariant {
    /// Ink dots.
    #[default]
    Ink,
    /// Paper dots.
    Paper,
}

/// What a [`FlashDealStrip`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlashDealStripEvent {
    /// The deal on show was opened.
    #[args(index)]
    Open(u32),
}

/// today's deals run along a dot-matrix strip one after another, the time left beside it, a key opening the deal on show.
#[component]
pub fn FlashDealStrip(props: FlashDealStripProps, cx: Scope<FlashDealStripEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    dot_matrix_display().label(copy::FD_LABEL()).messages(props.deals).value(Prop::bind(move || at.get())).on_change(move |i: &u32| at.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { FlashDealStripVariant::Ink => DotMatrixDisplayVariant::Ink, FlashDealStripVariant::Paper => DotMatrixDisplayVariant::Paper }))
                )
                .child(
                    countdown().label(copy::FD_ENDS()).target(props.ends).units(split(copy::FD_UNITS())).done(copy::FD_OVER()).variant(CountdownVariant::Inline).size(Size::Small)
                )
                .child(
                    button().label(copy::FD_OPEN()).variant(ButtonVariant::Accent).size(Size::Small).on_press(move || cx.emit(FlashDealStripEvent::Open(at.get())))
                )
        })
    })
}
