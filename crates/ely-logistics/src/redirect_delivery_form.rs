//! 0791 RedirectDeliveryForm: sending a parcel elsewhere: a new address, a locker, a neighbour or holding it at the depot, each opening the fields it needs, then redirected. (compose ad5a89da)

use ely_nsh_base::{AddressFormVariant, FormVariant, RadioGroupVariant, TextVariant, address_form, dropdown_menu, form, radio_group, text, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RedirectDeliveryForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RedirectDeliveryFormProps {
    /// The countries for a new address.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// The lockers nearby.
    #[prop(default)]
    pub lockers: Prop<Vec<SharedString>>,
    /// Choice rows or cards.
    #[prop(default)]
    pub variant: Prop<RedirectDeliveryFormVariant>,
}

/// The looks of [`RedirectDeliveryForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RedirectDeliveryFormVariant {
    /// Choice rows.
    #[default]
    List,
    /// Choice cards.
    Card,
}

/// What a [`RedirectDeliveryForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RedirectDeliveryFormEvent {
    /// The parcel was redirected.
    #[args(choice, details)]
    Redirect(u32, Vec<String>),
}

/// sending a parcel elsewhere: a new address, a locker, a neighbour or holding it at the depot, each opening the fields it needs, then redirected.
#[component]
pub fn RedirectDeliveryForm(props: RedirectDeliveryFormProps, cx: Scope<RedirectDeliveryFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let choice = signal(0u32);
            let details = signal(Vec::<String>::new());
            let locker = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let fields = dynamic(move || match choice.get() {
                0 => address_form().title(copy::RX_ADDRESS()).labels(split(copy::RX_FIELDS())).countries(props.countries.get()).variant(AddressFormVariant::Column).on_change(move |v: &Vec<String>| details.set(v.clone())).into_element(),
                1 => dropdown_menu().label(copy::RX_LOCKER()).trigger(copy::RX_PICK()).items(props.lockers.get()).value(locker.get()).checked(copy::RX_CHECKED())
                    .on_change(move |i: &u32| { locker.set(*i); details.set(vec![props.lockers.with(|l| l.get(*i as usize).map(|s| s.to_string()).unwrap_or_default())]) }).into_element(),
                2 => text_field().label(copy::RX_NEIGHBOUR()).placeholder(copy::RX_NEIGHBOUR_HINT()).on_change(move |v: &String| details.set(vec![v.clone()])).into_element(),
                _ => text().text(copy::RX_HOLD()).variant(TextVariant::Muted).into_element(),
            });
            form().title(copy::RX_TITLE()).submit(copy::RX_SUBMIT()).variant(FormVariant::Sheet).on_submit(move || cx.emit(RedirectDeliveryFormEvent::Redirect(choice.get(), details.get())))
                .child(
                    radio_group().label(copy::RX_CHOICE()).items(split(copy::RX_CHOICES())).value(Prop::bind(move || choice.get())).on_change(move |i: &u32| { choice.set(*i); details.set(Vec::new()) })
                        .variant(Prop::bind(move || match props.variant.get() { RedirectDeliveryFormVariant::List => RadioGroupVariant::List, RedirectDeliveryFormVariant::Card => RadioGroupVariant::Card }))
                )
                .child(
                    fields
                )
        })
    })
}
