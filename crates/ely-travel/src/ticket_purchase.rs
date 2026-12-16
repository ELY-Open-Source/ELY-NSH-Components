//! 1757 TicketPurchase: buying tickets: the kinds with their prices, how many, and a pay key that spins while it pays. (compose cd2e5442)

use ely_nsh_base::{FormVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, form, number_field, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TicketPurchase`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TicketPurchaseProps {
    /// The ticket kinds.
    #[prop(default)]
    pub tickets: Prop<Vec<SharedString>>,
    /// A line under each kind.
    #[prop(default)]
    pub rules: Prop<Vec<SharedString>>,
    /// Each kind's price, as shown.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// Payment is under way.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<TicketPurchaseVariant>,
}

/// The looks of [`TicketPurchase`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TicketPurchaseVariant {
    /// Cards.
    #[default]
    Cards,
    /// A list.
    List,
}

/// What a [`TicketPurchase`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TicketPurchaseEvent {
    /// A kind was chosen.
    #[args(ticket)]
    Kind(u32),
    /// Pay was pressed with the count.
    #[args(count)]
    Buy(u32),
}

/// buying tickets: the kinds with their prices, how many, and a pay key that spins while it pays.
#[component]
pub fn TicketPurchase(props: TicketPurchaseProps, cx: Scope<TicketPurchaseEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let count = signal(1u32);
            form().title(copy::TK_TITLE()).submit(copy::TK_PAY()).reset(copy::TK_RESET()).loading(props.loading).variant(FormVariant::Sheet)
                .on_submit(move || cx.emit(TicketPurchaseEvent::Buy(count.get_untracked())))
                .child(
                    radio_group().label(copy::TK_KIND()).items(props.tickets).hints(props.rules).meta(props.prices).value(0u32)
                        .variant(Prop::bind(move || match props.variant.get() { TicketPurchaseVariant::Cards => RadioGroupVariant::Card, TicketPurchaseVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| cx.emit(TicketPurchaseEvent::Kind(*i)))
                )
                .child(
                    number_field().label(copy::TK_COUNT()).value(1.0).range(NumberRange::new(1.0, 10.0, 1.0)).units(split(copy::TK_UNIT())).variant(NumberFieldVariant::Stepper)
                        .on_change(move |v: &f64| count.set(*v as u32))
                )
        })
    })
}
