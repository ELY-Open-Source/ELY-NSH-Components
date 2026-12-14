//! 0785 DeliveryAttemptForm: a delivery that did not happen: why, what happens next, a note for the recipient, recorded with a key. (compose ad5a89da)

use ely_nsh_base::{FormVariant, RadioGroupVariant, TextAreaVariant, form, radio_group, segmented_control, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeliveryAttemptForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeliveryAttemptFormProps {
    /// Reason rows or cards.
    #[prop(default)]
    pub variant: Prop<DeliveryAttemptFormVariant>,
}

/// The looks of [`DeliveryAttemptForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeliveryAttemptFormVariant {
    /// Reason rows.
    #[default]
    List,
    /// Reason cards.
    Card,
}

/// What a [`DeliveryAttemptForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeliveryAttemptFormEvent {
    /// The attempt was recorded.
    #[args(reason, next, note)]
    Record(u32, u32, String),
}

/// a delivery that did not happen: why, what happens next, a note for the recipient, recorded with a key.
#[component]
pub fn DeliveryAttemptForm(props: DeliveryAttemptFormProps, cx: Scope<DeliveryAttemptFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let reason = signal(0u32);
            let next = signal(0u32);
            let note = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::DA_TITLE()).submit(copy::DA_RECORD()).variant(FormVariant::Bare).on_submit(move || cx.emit(DeliveryAttemptFormEvent::Record(reason.get(), next.get(), note.get())))
                .child(
                    radio_group().label(copy::DA_REASON()).items(split(copy::DA_REASONS())).value(Prop::bind(move || reason.get())).on_change(move |i: &u32| reason.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { DeliveryAttemptFormVariant::List => RadioGroupVariant::List, DeliveryAttemptFormVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    segmented_control().label(copy::DA_NEXT()).items(split(copy::DA_NEXTS())).value(Prop::bind(move || next.get())).on_change(move |i: &u32| next.set(*i))
                )
                .child(
                    text_area().label(copy::DA_NOTE()).placeholder(copy::DA_NOTE_HINT()).max(200).variant(TextAreaVariant::Grow).on_change(move |v: &String| note.set(v.clone()))
                )
        })
    })
}
