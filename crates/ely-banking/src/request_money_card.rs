//! 0503 RequestMoneyCard: asking someone for money: their avatar on a card, the amount and what it is for, sent with the card's key. (compose e926d1c2)

use ely_nsh_base::{AvatarVariant, CardVariant, NumberFieldVariant, NumberRange, Size, TextAreaVariant, avatar, card, number_field, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RequestMoneyCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RequestMoneyCardProps {
    /// Who is asked.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Outlined or rail card.
    #[prop(default)]
    pub variant: Prop<RequestMoneyCardVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`RequestMoneyCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RequestMoneyCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A card with a rail.
    Rail,
}

/// What a [`RequestMoneyCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RequestMoneyCardEvent {
    /// The request was sent.
    #[args(amount, note)]
    Request(f64, String),
}

/// asking someone for money: their avatar on a card, the amount and what it is for, sent with the card's key.
#[component]
pub fn RequestMoneyCard(props: RequestMoneyCardProps, cx: Scope<RequestMoneyCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let amount = signal(0.0f64);
            let note = signal(String::new());
            card().title(copy::RM_TITLE()).body(props.name).action(copy::RM_SEND())
                .variant(Prop::bind(move || match props.variant.get() { RequestMoneyCardVariant::Outline => CardVariant::Outline, RequestMoneyCardVariant::Rail => CardVariant::Rail }))
                .on_action(move || if amount.get() > 0.0 { cx.emit(RequestMoneyCardEvent::Request(amount.get(), note.get())) })
                .child(
                    avatar().name(props.name).variant(AvatarVariant::Round).size(Size::Large)
                )
                .child(
                    number_field().label(copy::RM_AMOUNT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 1e7, 0.01)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    text_area().label(copy::RM_NOTE()).placeholder(copy::RM_NOTE_HINT()).max(80).variant(TextAreaVariant::Grow).value(Prop::bind(move || SharedString::from(note.get())))
                        .on_change(move |v: &String| note.set(v.clone()))
                )
        })
    })
}
