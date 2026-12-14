//! 2236 ScrapReporting: logging scrap: the order, why it was scrapped, how many, a photo of it, and a key to report it. (compose 0b56c0d9)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ImageUploaderVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, StackVariant, button, heading, image_uploader, number_field, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ScrapReporting`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ScrapReportingProps {
    /// The work order.
    #[prop(default)]
    pub order: Prop<SharedString>,
    /// Each scrap reason.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<ScrapReportingVariant>,
}

/// The looks of [`ScrapReporting`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ScrapReportingVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`ScrapReporting`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ScrapReportingEvent {
    /// The scrap was reported.
    #[args(reason, quantity)]
    Report(u32, f64),
}

/// logging scrap: the order, why it was scrapped, how many, a photo of it, and a key to report it.
#[component]
pub fn ScrapReporting(props: ScrapReportingProps, cx: Scope<ScrapReportingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let reason = signal(0u32);
            let qty = signal(1.0f64);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SV_TITLE()).index(props.order).variant(HeadingVariant::Section)
                )
                .child(
                    radio_group().label(copy::SV_REASON()).items(props.reasons).value(Prop::bind(move || reason.get()))
                        .variant(Prop::bind(move || match props.variant.get() { ScrapReportingVariant::List => RadioGroupVariant::List, ScrapReportingVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| reason.set(*i))
                )
                .child(
                    number_field().label(copy::SV_QUANTITY()).value(Prop::bind(move || qty.get())).range(NumberRange::new(1.0, 9_999.0, 1.0)).variant(NumberFieldVariant::Stepper).on_change(move |v: &f64| qty.set(*v))
                )
                .child(
                    image_uploader().label(copy::SV_PHOTO()).labels(split(copy::SV_PHOTO_WORDS())).variant(ImageUploaderVariant::Wide)
                )
                .child(
                    button().label(copy::SV_REPORT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ScrapReportingEvent::Report(reason.get_untracked(), qty.get_untracked())))
                )
        })
    })
}
