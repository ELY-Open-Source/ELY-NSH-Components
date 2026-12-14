//! 0665 FlashSaleCountdown: a flash sale: segments counting down to its end, the deal price over the old one, a bar of how much has been claimed and a buy key. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CountdownVariant, HeadingVariant, PanelVariant, ProgressBarVariant, Size, StackVariant, TextVariant, button, countdown, heading, panel, progress_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FlashSaleCountdown`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FlashSaleCountdownProps {
    /// When the sale ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// The share already sold, 0 to 1.
    #[prop(default)]
    pub claimed: Prop<f64>,
    /// The sale price.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// The price before the sale.
    #[prop(default)]
    pub was: Prop<SharedString>,
    /// Segment or inline countdown.
    #[prop(default)]
    pub variant: Prop<FlashSaleCountdownVariant>,
    /// The countdown's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`FlashSaleCountdown`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FlashSaleCountdownVariant {
    /// Segment digits.
    #[default]
    Segments,
    /// Inline digits.
    Inline,
}

/// What a [`FlashSaleCountdown`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FlashSaleCountdownEvent {
    /// The deal was bought.
    Buy,
}

/// a flash sale: segments counting down to its end, the deal price over the old one, a bar of how much has been claimed and a buy key.
#[component]
pub fn FlashSaleCountdown(props: FlashSaleCountdownProps, cx: Scope<FlashSaleCountdownEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::FL_TITLE()).variant(PanelVariant::Ink)
                .child(
                    countdown().label(copy::FL_ENDS()).target(props.ends).units(split(copy::FL_UNITS())).done(copy::FL_OVER()).size(props.size)
                        .variant(Prop::bind(move || match props.variant.get() { FlashSaleCountdownVariant::Segments => CountdownVariant::Segments, FlashSaleCountdownVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.price).variant(HeadingVariant::Title)
                        )
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::FL_WAS().replace("{price}", &props.was.get()))))
                        )
                )
                .child(
                    progress_bar().label(copy::FL_CLAIMED()).value(props.claimed).format(copy::FL_CLAIMED_FORMAT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    button().label(copy::FL_BUY()).variant(ButtonVariant::Accent).size(Size::Large).on_press(move || cx.emit(FlashSaleCountdownEvent::Buy))
                )
        })
    })
}
