//! 0897 RefillRequest: asking for refills: the medicines ticked with refills left under each, the pharmacy picked, delivery or pickup switched, and a key to send once one is ticked. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, RadioGroupVariant, StackVariant, button, checkbox_group, radio_group, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RefillRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RefillRequestProps {
    /// The medicines that can be refilled.
    #[prop(default)]
    pub medicines: Prop<Vec<SharedString>>,
    /// Refills left on each.
    #[prop(default)]
    pub left: Prop<Vec<SharedString>>,
    /// The pharmacies.
    #[prop(default)]
    pub pharmacies: Prop<Vec<SharedString>>,
    /// Pharmacy rows or cards.
    #[prop(default)]
    pub variant: Prop<RefillRequestVariant>,
}

/// The looks of [`RefillRequest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RefillRequestVariant {
    /// Pharmacy rows.
    #[default]
    List,
    /// Pharmacy cards.
    Card,
}

/// What a [`RefillRequest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RefillRequestEvent {
    /// The request was sent.
    #[args(medicines, pharmacy, delivery)]
    Send(Vec<String>, u32, bool),
}

/// asking for refills: the medicines ticked with refills left under each, the pharmacy picked, delivery or pickup switched, and a key to send once one is ticked.
#[component]
pub fn RefillRequest(props: RefillRequestProps, cx: Scope<RefillRequestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<String>::new());
            let shop = signal(0u32);
            let deliver = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    checkbox_group().label(copy::RR_MEDICINES()).items(props.medicines).hints(props.left).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    radio_group().label(copy::RR_PHARMACY()).items(props.pharmacies).value(Prop::bind(move || shop.get())).on_change(move |i: &u32| shop.set(*i))
                        .variant(Prop::bind(move || match props.variant.get() { RefillRequestVariant::List => RadioGroupVariant::List, RefillRequestVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    switch().label(copy::RR_DELIVER()).hint(copy::RR_DELIVER_HINT()).on(copy::RR_ON()).off(copy::RR_OFF()).on_change(move |b: &bool| deliver.set(*b))
                )
                .child(
                    button().label(copy::RR_SEND()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || picked.with(|p| p.is_empty()))).on_press(move || cx.emit(RefillRequestEvent::Send(picked.get(), shop.get(), deliver.get())))
                )
        })
    })
}
