//! 0894 MedicationCard: one medicine: its picture, name and strength, how to take it, the dose, times a day and tablets left on a strip, and keys to take it now or skip. (compose 7c58d73b)

use ely_nsh_base::{ButtonGroupVariant, CardVariant, ImageVariant, button_group, card, image, kpi_strip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MedicationCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MedicationCardProps {
    /// The medicine.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its strength.
    #[prop(default)]
    pub strength: Prop<SharedString>,
    /// How to take it.
    #[prop(default)]
    pub how: Prop<SharedString>,
    /// A picture of the tablet or pack.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Dose, times a day, tablets left.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<MedicationCardVariant>,
}

/// The looks of [`MedicationCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MedicationCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`MedicationCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MedicationCardEvent {
    /// Taking a dose was recorded.
    Take,
    /// A dose was skipped.
    Skip,
}

/// one medicine: its picture, name and strength, how to take it, the dose, times a day and tablets left on a strip, and keys to take it now or skip.
#[component]
pub fn MedicationCard(props: MedicationCardProps, cx: Scope<MedicationCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.name).body(props.how).meta(props.strength)
                .variant(Prop::bind(move || match props.variant.get() { MedicationCardVariant::Outline => CardVariant::Outline, MedicationCardVariant::Ink => CardVariant::Ink }))
                .child(
                    image().src(props.src).alt(props.name).fallback(copy::MC_NO_IMAGE()).ratio(2.0).variant(ImageVariant::Plate)
                )
                .child(
                    kpi_strip().label(copy::MC_LABEL()).items(split(copy::MC_FIELDS())).values(props.values)
                )
                .child(
                    button_group().label(copy::MC_ACTIONS()).items(split(copy::MC_KEYS())).variant(ButtonGroupVariant::Primary)
                        .on_press(move |i: &u32| cx.emit(if *i == 0 { MedicationCardEvent::Take } else { MedicationCardEvent::Skip }))
                )
        })
    })
}
