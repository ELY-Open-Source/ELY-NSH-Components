//! 0836 DoctorCard: a doctor to book: their photo, name and specialty, figures like rating and years in practice, whether they take patients now, their patient score as lit steps, and a key to book. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, UserCardVariant, button, rating, stack, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DoctorCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DoctorCardProps {
    /// The doctor's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their specialty.
    #[prop(default)]
    pub specialty: Prop<SharedString>,
    /// Their photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Their figures: rating, years, languages.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The patient score, 0 to 5.
    #[prop(default)]
    pub score: Prop<u32>,
    /// 0 taking patients, 1 limited, 2 full, 3 away.
    #[prop(default)]
    pub presence: Prop<u32>,
    /// Card or hover card.
    #[prop(default)]
    pub variant: Prop<DoctorCardVariant>,
}

/// The looks of [`DoctorCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DoctorCardVariant {
    /// A card.
    #[default]
    Card,
    /// A hover card.
    Hover,
}

/// What a [`DoctorCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DoctorCardEvent {
    /// Booking was asked for.
    Book,
    /// A message was asked for.
    Message,
}

/// a doctor to book: their photo, name and specialty, figures like rating and years in practice, whether they take patients now, their patient score as lit steps, and a key to book.
#[component]
pub fn DoctorCard(props: DoctorCardProps, cx: Scope<DoctorCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    user_card().name(props.name).bio(props.specialty).src(props.src).stats(split(copy::DC_STATS())).values(props.values).labels(split(copy::DC_WORDS())).presence(props.presence)
                        .variant(Prop::bind(move || match props.variant.get() { DoctorCardVariant::Card => UserCardVariant::Card, DoctorCardVariant::Hover => UserCardVariant::Hover }))
                        .on_message(move || cx.emit(DoctorCardEvent::Message))
                )
                .child(
                    rating().label(copy::DC_SCORE()).value(props.score).total(5).step(copy::DC_STEP()).format(copy::DC_FORMAT()).disabled(true).size(Size::Small)
                )
                .child(
                    button().label(copy::DC_BOOK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.presence.get() >= 2)).on_press(move || cx.emit(DoctorCardEvent::Book))
                )
        })
    })
}
