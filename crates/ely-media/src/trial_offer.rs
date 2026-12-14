//! 2048 TrialOffer: a free trial: how many days free, the price after it, what happens when it ends, the time left on the offer, and a start key. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, CardVariant, CountdownVariant, Size, StackVariant, caption, card, countdown, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrialOffer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrialOfferProps {
    /// Days free.
    #[prop(default)]
    pub days: Prop<u32>,
    /// The price after.
    #[prop(default)]
    pub price: Prop<SharedString>,
    /// When the offer ends, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub ends: Prop<f64>,
    /// Ink or outline.
    #[prop(default)]
    pub variant: Prop<TrialOfferVariant>,
}

/// The looks of [`TrialOffer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrialOfferVariant {
    /// Ink.
    #[default]
    Ink,
    /// Outline.
    Outline,
}

/// What a [`TrialOffer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrialOfferEvent {
    /// The start key was pressed.
    Start,
}

/// a free trial: how many days free, the price after it, what happens when it ends, the time left on the offer, and a start key.
#[component]
pub fn TrialOffer(props: TrialOfferProps, cx: Scope<TrialOfferEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().action(copy::TO_START())
                .title(Prop::bind(move || SharedString::from(copy::TO_TITLE().replace("{n}", &props.days.get().to_string()))))
                .meta(Prop::bind(move || SharedString::from(copy::TO_THEN().replace("{price}", &props.price.get()))))
                .variant(Prop::bind(move || match props.variant.get() { TrialOfferVariant::Ink => CardVariant::Ink, TrialOfferVariant::Outline => CardVariant::Outline }))
                .on_action(move || cx.emit(TrialOfferEvent::Start))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            countdown().label(copy::TO_ENDS()).target(props.ends).units(split(copy::TO_UNITS())).done(copy::TO_OVER()).variant(CountdownVariant::Inline).size(Size::Small)
                        )
                        .child(
                            caption().text(copy::TO_TERMS()).variant(CaptionVariant::Note)
                        )
                )
        })
    })
}
