//! 0664 DeliveryRatingPrompt: rating a delivery: stars for the courier, quick tags for what went well or wrong, sent with a key and thanked in place. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CalloutVariant, PanelVariant, RatingVariant, Size, StackVariant, button, callout, chip_select, panel, rating, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeliveryRatingPrompt`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeliveryRatingPromptProps {
    /// Who delivered.
    #[prop(default)]
    pub courier: Prop<SharedString>,
    /// Pads or bars for the stars.
    #[prop(default)]
    pub variant: Prop<DeliveryRatingPromptVariant>,
    /// The stars' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`DeliveryRatingPrompt`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeliveryRatingPromptVariant {
    /// Star pads.
    #[default]
    Pads,
    /// Star bars.
    Bars,
}

/// What a [`DeliveryRatingPrompt`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeliveryRatingPromptEvent {
    /// The rating was sent.
    #[args(stars, tags)]
    Submit(u32, Vec<String>),
}

/// rating a delivery: stars for the courier, quick tags for what went well or wrong, sent with a key and thanked in place.
#[component]
pub fn DeliveryRatingPrompt(props: DeliveryRatingPromptProps, cx: Scope<DeliveryRatingPromptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let stars = signal(0u32);
            let tags = signal(Vec::<SharedString>::new());
            let sent = signal(false);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let body = dynamic(move || if sent.get() { callout().title(copy::DR_THANKS()).body(copy::DR_THANKS_BODY()).variant(CalloutVariant::Note).into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(rating().label(copy::DR_STARS()).value(stars.get()).total(5).step(copy::DR_STAR()).format(copy::DR_STARS_OF()).size(props.size)
                        .variant(match props.variant.get() { DeliveryRatingPromptVariant::Pads => RatingVariant::Pads, DeliveryRatingPromptVariant::Bars => RatingVariant::Bars })
                        .on_change(move |n: &u32| stars.set(*n)))
                    .child(chip_select().label(copy::DR_TAGS()).items(split(copy::DR_TAG_NAMES())).value(tags.get()).on_change(move |v: &Vec<String>| tags.set(v.iter().map(|s| SharedString::from(s.clone())).collect())))
                    .child(button().label(copy::DR_SEND()).variant(ButtonVariant::Primary).disabled(stars.get() == 0)
                        .on_press(move || { sent.set(true); cx.emit(DeliveryRatingPromptEvent::Submit(stars.get(), tags.get().iter().map(|s| s.to_string()).collect())) }))
                    .into_element()
            });
            panel().variant(PanelVariant::Ruled).title(Prop::bind(move || SharedString::from(copy::DR_TITLE().replace("{courier}", &props.courier.get()))))
                .child(body)
        })
    })
}
