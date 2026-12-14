//! 1731 RideTypeSelector: which ride to take: a card per ride type with its seats and price, a tag on the fastest, and a line on what the price covers. (compose f117ead0)

use ely_nsh_base::{BadgeVariant, RadioGroupVariant, StackVariant, TextVariant, badge, radio_group, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RideTypeSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RideTypeSelectorProps {
    /// The ride types.
    #[prop(default)]
    pub types: Prop<Vec<SharedString>>,
    /// A line under each type: seats and wait.
    #[prop(default)]
    pub seats: Prop<Vec<SharedString>>,
    /// Each type's price, as shown.
    #[prop(default)]
    pub prices: Prop<Vec<SharedString>>,
    /// The type chosen.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Cards or a list.
    #[prop(default)]
    pub variant: Prop<RideTypeSelectorVariant>,
}

/// The looks of [`RideTypeSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RideTypeSelectorVariant {
    /// Cards.
    #[default]
    Cards,
    /// A list.
    List,
}

/// What a [`RideTypeSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RideTypeSelectorEvent {
    /// Another type was chosen.
    #[args(kind)]
    Change(u32),
}

/// which ride to take: a card per ride type with its seats and price, a tag on the fastest, and a line on what the price covers.
#[component]
pub fn RideTypeSelector(props: RideTypeSelectorProps, cx: Scope<RideTypeSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::RY_LABEL()).items(props.types).hints(props.seats).meta(props.prices).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { RideTypeSelectorVariant::Cards => RadioGroupVariant::Card, RideTypeSelectorVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| cx.emit(RideTypeSelectorEvent::Change(*i)))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(copy::RY_FASTEST()).variant(BadgeVariant::Accent)
                        )
                        .child(
                            text().text(copy::RY_NOTE()).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
