//! 2158 LimitedOffer: an offer for a short time: what it is, the time left on segments, how much of the stock is gone, the limit per player, and a buy key. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CalloutVariant, CaptionVariant, CountdownVariant, ProgressBarVariant, Size, StackVariant, button, callout, caption, countdown, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LimitedOffer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LimitedOfferProps {
    /// The offer.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// What it holds.
    #[prop(default)]
    pub detail: Prop<SharedString>,
    /// When it ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// How much of the stock is gone, 0 to 100.
    #[prop(default)]
    pub gone: Prop<f64>,
    /// Its price.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// A note or warning.
    #[prop(default)]
    pub variant: Prop<LimitedOfferVariant>,
}

/// The looks of [`LimitedOffer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LimitedOfferVariant {
    /// A note.
    #[default]
    Note,
    /// A warning.
    Warning,
}

/// What a [`LimitedOffer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LimitedOfferEvent {
    /// Buy was pressed.
    Buy,
}

/// an offer for a short time: what it is, the time left on segments, how much of the stock is gone, the limit per player, and a buy key.
#[component]
pub fn LimitedOffer(props: LimitedOfferProps, cx: Scope<LimitedOfferEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(props.title).body(props.detail)
                        .variant(Prop::bind(move || match props.variant.get() { LimitedOfferVariant::Note => CalloutVariant::Note, LimitedOfferVariant::Warning => CalloutVariant::Warning }))
                )
                .child(
                    countdown().label(copy::LF_LEFT()).target(props.ends).units(split(copy::LF_UNITS())).done(copy::LF_OVER()).variant(CountdownVariant::Segments)
                )
                .child(
                    progress_bar().label(copy::LF_STOCK()).value(props.gone).format(copy::LF_GONE()).variant(ProgressBarVariant::Cells).size(Size::Small)
                )
                .child(
                    caption().text(copy::LF_LIMIT()).variant(CaptionVariant::Note)
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(copy::LF_BUY().replace("{price}", &props.price.get())))).variant(ButtonVariant::Accent).on_press(move || cx.emit(LimitedOfferEvent::Buy))
                )
        })
    })
}
