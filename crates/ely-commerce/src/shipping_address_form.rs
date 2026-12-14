//! 0634 ShippingAddressForm: where to ship: the address in a form, a phone number for the courier, and a tick to keep it in the address book. (compose bb3b4726)

use ely_nsh_base::{AddressFormVariant, FormVariant, TextFieldVariant, address_form, checkbox, form, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShippingAddressForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShippingAddressFormProps {
    /// The countries shipped to.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// Street, city, region, postal code and country.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Why the postal code is refused; empty when it is fine.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Fields in a grid or a column.
    #[prop(default)]
    pub variant: Prop<ShippingAddressFormVariant>,
}

/// The looks of [`ShippingAddressForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShippingAddressFormVariant {
    /// Fields in a grid.
    #[default]
    Grid,
    /// Fields in a column.
    Column,
}

/// What a [`ShippingAddressForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShippingAddressFormEvent {
    /// The address was used, phone and keep flag last.
    #[args(address)]
    Submit(Vec<String>),
}

/// where to ship: the address in a form, a phone number for the courier, and a tick to keep it in the address book.
#[component]
pub fn ShippingAddressForm(props: ShippingAddressFormProps, cx: Scope<ShippingAddressFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let address = signal(Vec::<String>::new());
            effect(move || address.set(props.value.get().iter().map(|s| s.to_string()).collect()));
            let phone = signal(String::new());
            let keep = signal(true);
            form().title(copy::SA_TITLE()).submit(copy::SA_SUBMIT()).reset(copy::SA_RESET()).variant(FormVariant::Sheet).invalid(Prop::bind(move || !props.error.with(|e| e.is_empty())))
                .on_submit(move || cx.emit(ShippingAddressFormEvent::Submit(address.get().into_iter().chain([phone.get(), keep.get().to_string()]).collect())))
                .child(
                    address_form().title(copy::SA_ADDRESS()).labels(split(copy::SA_LABELS())).countries(props.countries).error(props.error).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { ShippingAddressFormVariant::Grid => AddressFormVariant::Grid, ShippingAddressFormVariant::Column => AddressFormVariant::Column }))
                        .on_change(move |v: &Vec<String>| address.set(v.clone()))
                )
                .child(
                    text_field().label(copy::SA_PHONE()).hint(copy::SA_PHONE_HINT()).variant(TextFieldVariant::Phone).on_change(move |v: &String| phone.set(v.clone()))
                )
                .child(
                    checkbox().label(copy::SA_KEEP()).checked(Prop::bind(move || keep.get())).on_change(move |v: &bool| keep.set(*v))
                )
        })
    })
}
