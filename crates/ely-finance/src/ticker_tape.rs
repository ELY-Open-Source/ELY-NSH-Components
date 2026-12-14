//! 0363 TickerTape: quotes marching across a dot-matrix tape, a live lamp beside it; the arrows step to the next quote. (compose b5d59089)

use ely_nsh_base::{DotMatrixDisplayVariant, LedIndicatorVariant, Size, StackVariant, dot_matrix_display, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TickerTape`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TickerTapeProps {
    /// One message per instrument, as the caller writes it.
    #[prop(default)]
    pub quotes: Prop<Vec<SharedString>>,
    /// The feed is streaming.
    #[prop(default)]
    pub live: Prop<bool>,
    /// Ink or paper tape.
    #[prop(default)]
    pub variant: Prop<TickerTapeVariant>,
    /// The dot size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TickerTape`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TickerTapeVariant {
    /// Lit dots on ink.
    #[default]
    Ink,
    /// Dark dots on paper.
    Paper,
}

/// quotes marching across a dot-matrix tape, a live lamp beside it; the arrows step to the next quote.
#[component]
pub fn TickerTape(props: TickerTapeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            stack().variant(StackVariant::Row).size(props.size)
                .child(
                    led_indicator().label(copy::TT_FEED()).lit(props.live).on(copy::TT_LIVE()).off(copy::TT_PAUSED()).variant(LedIndicatorVariant::Signal).size(props.size)
                )
                .child(
                    dot_matrix_display().label(copy::TT_TITLE()).messages(props.quotes).value(Prop::bind(move || at.get())).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { TickerTapeVariant::Ink => DotMatrixDisplayVariant::Ink, TickerTapeVariant::Paper => DotMatrixDisplayVariant::Paper }))
                        .on_change(move |i: &u32| at.set(*i))
                )
        })
    })
}
