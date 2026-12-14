//! 1556 EmergencyCall: calling for help: the service to call with its number, the home's address to read out, and a key held to call. (compose 7fde77d6)

use ely_nsh_base::{DescriptionListVariant, HoldButtonVariant, RadioGroupVariant, Size, StackVariant, description_list, hold_button, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EmergencyCall`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EmergencyCallProps {
    /// The service: 0 police, 1 fire, 2 ambulance.
    #[prop(default)]
    pub service: Prop<u32>,
    /// The home's address.
    #[prop(default)]
    pub address: Prop<SharedString>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<EmergencyCallVariant>,
}

/// The looks of [`EmergencyCall`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EmergencyCallVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`EmergencyCall`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EmergencyCallEvent {
    /// Another service was chosen.
    #[args(index)]
    Service(u32),
    /// The call was placed.
    Call,
}

/// calling for help: the service to call with its number, the home's address to read out, and a key held to call.
#[component]
pub fn EmergencyCall(props: EmergencyCallProps, cx: Scope<EmergencyCallEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::EC_SERVICE()).items(split(copy::EC_SERVICES())).hints(split(copy::EC_NUMBERS())).value(props.service).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { EmergencyCallVariant::List => RadioGroupVariant::List, EmergencyCallVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| cx.emit(EmergencyCallEvent::Service(*i)))
                )
                .child(
                    description_list().title(copy::EC_READ()).terms(split(copy::EC_TERMS())).details(Prop::bind(move || vec![props.address.get()])).variant(DescriptionListVariant::Rows)
                )
                .child(
                    hold_button().label(copy::EC_CALL()).variant(HoldButtonVariant::Emergency).on_confirm(move || cx.emit(EmergencyCallEvent::Call))
                )
        })
    })
}
