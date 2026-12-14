//! 0695 CustomerProfile: one customer: their card with orders and spend, the tags the shop gave them, and what they have done as a filterable log. (compose bb3b4726)

use ely_nsh_base::{ActivityLogVariant, StackVariant, TagInputVariant, UserCardVariant, activity_log, stack, tag_input, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CustomerProfile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CustomerProfileProps {
    /// The customer's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// A line about them.
    #[prop(default)]
    pub note: Prop<SharedString>,
    /// Orders, spent and average order.
    #[prop(default)]
    pub values: Prop<Vec<SharedString>>,
    /// The shop's tags for them.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// What they did, newest first.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Each action's kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// When each was done.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A ledger or lines log.
    #[prop(default)]
    pub variant: Prop<CustomerProfileVariant>,
}

/// The looks of [`CustomerProfile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CustomerProfileVariant {
    /// A ledger log.
    #[default]
    Ledger,
    /// A lines log.
    Lines,
}

/// What a [`CustomerProfile`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CustomerProfileEvent {
    /// Messaging the customer was asked for.
    Message,
}

/// one customer: their card with orders and spend, the tags the shop gave them, and what they have done as a filterable log.
#[component]
pub fn CustomerProfile(props: CustomerProfileProps, cx: Scope<CustomerProfileEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    user_card().name(props.name).bio(props.note).stats(split(copy::CF_STATS())).values(props.values).labels(split(copy::CF_WORDS())).presence(3).variant(UserCardVariant::Card)
                        .on_message(move || cx.emit(CustomerProfileEvent::Message))
                )
                .child(
                    tag_input().label(copy::CF_TAGS()).tags(props.tags).add(copy::CF_ADD_TAG()).placeholder(copy::CF_TAG_HINT()).remove(copy::CF_REMOVE_TAG()).variant(TagInputVariant::Ink)
                )
                .child(
                    activity_log().label(copy::CF_LOG()).actors(Prop::bind(move || vec![props.name.get(); props.actions.with(|a| a.len())])).actions(props.actions).kinds(props.kinds).times(props.times).labels(split(copy::CF_LOG_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { CustomerProfileVariant::Ledger => ActivityLogVariant::Ledger, CustomerProfileVariant::Lines => ActivityLogVariant::Lines }))
                )
        })
    })
}
