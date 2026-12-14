//! 0795 NeighborDelivery: leaving a parcel with a neighbour: their name and house number, a switch to tell the recipient, handed over once both are filled. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CardVariant, SwitchVariant, button, card, switch, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NeighborDelivery`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NeighborDeliveryProps {
    /// Who the parcel is for.
    #[prop(default)]
    pub recipient: Prop<SharedString>,
    /// Fill or dot switch.
    #[prop(default)]
    pub variant: Prop<NeighborDeliveryVariant>,
}

/// The looks of [`NeighborDelivery`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NeighborDeliveryVariant {
    /// A fill switch.
    #[default]
    Fill,
    /// A dot switch.
    Dot,
}

/// What a [`NeighborDelivery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NeighborDeliveryEvent {
    /// The parcel was handed over.
    #[args(name, house, notify)]
    Hand(String, String, bool),
}

/// leaving a parcel with a neighbour: their name and house number, a switch to tell the recipient, handed over once both are filled.
#[component]
pub fn NeighborDelivery(props: NeighborDeliveryProps, cx: Scope<NeighborDeliveryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            let house = signal(String::new());
            let notify = signal(true);
            card().title(copy::NB_TITLE()).meta(Prop::bind(move || SharedString::from(copy::NB_FOR().replace("{name}", &props.recipient.get())))).variant(CardVariant::Outline)
                .child(
                    text_field().label(copy::NB_NAME()).placeholder(copy::NB_NAME_HINT()).on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    text_field().label(copy::NB_HOUSE()).placeholder(copy::NB_HOUSE_HINT()).on_change(move |v: &String| house.set(v.clone()))
                )
                .child(
                    switch().label(copy::NB_NOTIFY()).on(copy::NB_ON()).off(copy::NB_OFF()).checked(Prop::bind(move || notify.get())).on_change(move |v: &bool| notify.set(*v))
                        .variant(Prop::bind(move || match props.variant.get() { NeighborDeliveryVariant::Fill => SwitchVariant::Fill, NeighborDeliveryVariant::Dot => SwitchVariant::Dot }))
                )
                .child(
                    button().label(copy::NB_HAND()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || name.with(|n| n.trim().is_empty()) || house.with(|h| h.trim().is_empty())))
                        .on_press(move || cx.emit(NeighborDeliveryEvent::Hand(name.get(), house.get(), notify.get())))
                )
        })
    })
}
