//! 1143 FeedbackWidget: a short note from a user: how the product feels on a scale, what it is about, what happened, whether they may be contacted, and a thank-you once sent. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, CalloutVariant, PanelVariant, RatingVariant, Size, StackVariant, button, callout, checkbox, chip_select, panel, rating, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FeedbackWidget`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FeedbackWidgetProps {
    /// What feedback can be about.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// Pads or bars for the scale.
    #[prop(default)]
    pub variant: Prop<FeedbackWidgetVariant>,
}

/// The looks of [`FeedbackWidget`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeedbackWidgetVariant {
    /// Pads.
    #[default]
    Pads,
    /// Bars.
    Bars,
}

/// What a [`FeedbackWidget`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeedbackWidgetEvent {
    /// The feedback was sent.
    #[args(score, topics, text, contact)]
    Send(u32, Vec<String>, String, bool),
}

/// a short note from a user: how the product feels on a scale, what it is about, what happened, whether they may be contacted, and a thank-you once sent.
#[component]
pub fn FeedbackWidget(props: FeedbackWidgetProps, cx: Scope<FeedbackWidgetEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let score = signal(0u32);
            let topics = signal(Vec::<String>::new());
            let note = signal(String::new());
            let contact = signal(false);
            let sent = signal(false);
            let pane = dynamic(move || if sent.get() { callout().title(copy::FB_THANKS()).body(copy::FB_THANKS_BODY()).variant(CalloutVariant::Note).into_element() } else {
                stack().variant(StackVariant::Column)
                    .child(rating().label(copy::FB_SCORE()).value(score.get()).total(5).step(copy::FB_STEP()).format(copy::FB_FORMAT())
                        .variant(match props.variant.get() { FeedbackWidgetVariant::Pads => RatingVariant::Pads, FeedbackWidgetVariant::Bars => RatingVariant::Bars }).on_change(move |v: &u32| score.set(*v)))
                    .child(chip_select().label(copy::FB_TOPIC()).items(props.topics.get()).value(topics.get().into_iter().map(SharedString::from).collect::<Vec<_>>()).size(Size::Small).on_change(move |v: &Vec<String>| topics.set(v.clone())))
                    .child(text_area().label(copy::FB_NOTE()).placeholder(copy::FB_NOTE_HINT()).max(1000).value(note.get()).on_change(move |v: &String| note.set(v.clone())))
                    .child(checkbox().label(copy::FB_CONTACT()).checked(contact.get()).size(Size::Small).on_change(move |v: &bool| contact.set(*v)))
                    .child(button().label(copy::FB_SEND()).variant(ButtonVariant::Primary).disabled(score.get() == 0).on_press(move || { sent.set(true); cx.emit(FeedbackWidgetEvent::Send(score.get(), topics.get(), note.get(), contact.get())) }))
                    .into_element() });
            panel().title(copy::FB_TITLE()).variant(PanelVariant::Inset)
                .child(
                    pane
                )
        })
    })
}
