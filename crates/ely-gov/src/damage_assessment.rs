//! 2469 DamageAssessment: assessing damage to a building: before and after pictures with a divider to compare, the damage grade, notes, and a key to record it. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, CardVariant, ImageCompareVariant, button, card, image_compare, segmented_control, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DamageAssessment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DamageAssessmentProps {
    /// The building assessed.
    #[prop(default)]
    pub address: Prop<SharedString>,
    /// The picture before.
    #[prop(default)]
    pub before: Prop<SharedString>,
    /// The picture after.
    #[prop(default)]
    pub after: Prop<SharedString>,
    /// Wipe or fade compare.
    #[prop(default)]
    pub variant: Prop<DamageAssessmentVariant>,
}

/// The looks of [`DamageAssessment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DamageAssessmentVariant {
    /// A wipe.
    #[default]
    Wipe,
    /// A fade.
    Fade,
}

/// What a [`DamageAssessment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DamageAssessmentEvent {
    /// The assessment was recorded.
    #[args(grade, notes)]
    Record(u32, String),
}

/// assessing damage to a building: before and after pictures with a divider to compare, the damage grade, notes, and a key to record it.
#[component]
pub fn DamageAssessment(props: DamageAssessmentProps, cx: Scope<DamageAssessmentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let grade = signal(0u32);
            let notes = signal(SharedString::default());
            card().title(props.address).meta(copy::DA_META()).variant(CardVariant::Rail)
                .child(
                    image_compare().before(props.before).after(props.after).labels(split(copy::DA_LABELS())).value(0.5).ratio(1.5)
                        .variant(Prop::bind(move || match props.variant.get() { DamageAssessmentVariant::Wipe => ImageCompareVariant::Wipe, DamageAssessmentVariant::Fade => ImageCompareVariant::Fade }))
                )
                .child(
                    segmented_control().label(copy::DA_GRADE()).items(split(copy::DA_GRADES())).value(Prop::bind(move || grade.get())).on_change(move |i: &u32| grade.set(*i))
                )
                .child(
                    text_area().label(copy::DA_NOTES()).value(Prop::bind(move || notes.get())).placeholder(copy::DA_NOTES_HINT()).max(500).on_change(move |v: &String| notes.set(SharedString::from(v.clone())))
                )
                .child(
                    button().label(copy::DA_RECORD()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DamageAssessmentEvent::Record(grade.get(), notes.get().to_string())))
                )
        })
    })
}
