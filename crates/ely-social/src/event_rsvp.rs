//! 1910 EventRsvp: the reply to an event: going, maybe or not going, how many guests you bring, a note to the host, and the send key. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, FormVariant, NumberFieldVariant, NumberRange, SegmentedControlVariant, TextAreaVariant, caption, form, number_field, segmented_control, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EventRsvp`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EventRsvpProps {
    /// The event replied to.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The answer as it stands: 0 going, 1 maybe, 2 not going.
    #[prop(default)]
    pub answer: Prop<u32>,
    /// The most guests one may bring; 0 hides the count.
    #[prop(default)]
    pub guests: Prop<u32>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<EventRsvpVariant>,
}

/// The looks of [`EventRsvp`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EventRsvpVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`EventRsvp`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EventRsvpEvent {
    /// The reply was sent: 0 going, 1 maybe, 2 not going.
    #[args(answer)]
    Send(u32),
    /// The guest count changed.
    #[args(guests)]
    Guests(f64),
}

/// the reply to an event: going, maybe or not going, how many guests you bring, a note to the host, and the send key.
#[component]
pub fn EventRsvp(props: EventRsvpProps, cx: Scope<EventRsvpEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let answer = signal(props.answer.get_untracked());
            let bring = dynamic(move || if props.guests.get() > 0 && answer.get() == 0 { number_field().label(copy::ER_GUESTS()).value(0.0).range(NumberRange::new(0.0, props.guests.get() as f64, 1.0)).units(split(copy::ER_PEOPLE())).variant(NumberFieldVariant::Stepper)
              .on_change(move |v: &f64| cx.emit(EventRsvpEvent::Guests(*v))).into_element() } else { caption().text(copy::ER_NO_GUESTS()).variant(CaptionVariant::Note).into_element() });
            form().title(props.title).submit(copy::ER_SEND()).reset(copy::ER_RESET())
                .variant(Prop::bind(move || match props.variant.get() { EventRsvpVariant::Sheet => FormVariant::Sheet, EventRsvpVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(EventRsvpEvent::Send(answer.get_untracked())))
                .on_reset(move || answer.set(props.answer.get_untracked()))
                .child(
                    segmented_control().label(copy::ER_ANSWER()).items(split(copy::ER_ANSWERS())).value(answer).variant(SegmentedControlVariant::Solid)
                        .on_change(move |i: &u32| answer.set(*i))
                )
                .child(
                    bring
                )
                .child(
                    text_area().label(copy::ER_NOTE()).placeholder(copy::ER_NOTE_HINT()).max(200u32).variant(TextAreaVariant::Fixed)
                )
        })
    })
}
