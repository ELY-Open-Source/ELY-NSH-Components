//! 0832 EmergencyContactCard: who to call in an emergency: their photo, name and relation, their phone number, and keys to call, message or change them. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, PanelVariant, UserCardVariant, button, panel, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmergencyContactCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmergencyContactCardProps {
    /// The contact's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// How they are related.
    #[prop(default)]
    pub relation: Prop<SharedString>,
    /// Their phone number.
    #[prop(default)]
    pub phone: Prop<SharedString>,
    /// Their photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Card or hover card.
    #[prop(default)]
    pub variant: Prop<EmergencyContactCardVariant>,
}

/// The looks of [`EmergencyContactCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmergencyContactCardVariant {
    /// A card.
    #[default]
    Card,
    /// A hover card.
    Hover,
}

/// What a [`EmergencyContactCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmergencyContactCardEvent {
    /// Calling was asked for.
    Call,
    /// A message was asked for.
    Message,
    /// Changing the contact was asked for.
    Edit,
}

/// who to call in an emergency: their photo, name and relation, their phone number, and keys to call, message or change them.
#[component]
pub fn EmergencyContactCard(props: EmergencyContactCardProps, cx: Scope<EmergencyContactCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::EC_TITLE()).variant(PanelVariant::Inset)
                .child(
                    user_card().name(props.name).bio(props.relation).src(props.src).stats(split(copy::EC_STATS())).values(Prop::bind(move || vec![props.phone.get()])).labels(split(copy::EC_WORDS())).presence(3)
                        .variant(Prop::bind(move || match props.variant.get() { EmergencyContactCardVariant::Card => UserCardVariant::Card, EmergencyContactCardVariant::Hover => UserCardVariant::Hover }))
                        .on_call(move || cx.emit(EmergencyContactCardEvent::Call)).on_message(move || cx.emit(EmergencyContactCardEvent::Message))
                )
                .child(
                    button().label(copy::EC_EDIT()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(EmergencyContactCardEvent::Edit))
                )
        })
    })
}
