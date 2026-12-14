//! 1109 BillingAddressForm: where invoices are addressed: the company name, the address in its fields, and the email invoices go to, saved with a key. (compose 3f0af7ff)

use ely_nsh_base::{AddressFormVariant, FormVariant, Size, TextFieldVariant, address_form, form, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BillingAddressForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BillingAddressFormProps {
    /// The countries to choose from.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// The address to start with: street, city, region, postal code, country.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Fields in a grid or a column.
    #[prop(default)]
    pub variant: Prop<BillingAddressFormVariant>,
}

/// The looks of [`BillingAddressForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BillingAddressFormVariant {
    /// A grid.
    #[default]
    Grid,
    /// A column.
    Column,
}

/// What a [`BillingAddressForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BillingAddressFormEvent {
    /// The address was saved.
    #[args(company, address, email)]
    Save(String, Vec<String>, String),
}

/// where invoices are addressed: the company name, the address in its fields, and the email invoices go to, saved with a key.
#[component]
pub fn BillingAddressForm(props: BillingAddressFormProps, cx: Scope<BillingAddressFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let company = signal(String::new());
            let address = signal(None::<Vec<String>>);
            let email = signal(String::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            form().title(copy::BA_TITLE()).submit(copy::BA_SAVE()).variant(FormVariant::Bare)
                .on_submit(move || cx.emit(BillingAddressFormEvent::Save(company.get(), address.get().unwrap_or_else(|| props.value.get().iter().map(|s| s.to_string()).collect()), email.get())))
                .child(
                    text_field().label(copy::BA_COMPANY()).size(Size::Small).on_change(move |v: &String| company.set(v.clone()))
                )
                .child(
                    address_form().title(copy::BA_ADDRESS()).labels(split(copy::BA_FIELDS())).countries(props.countries).error(copy::BA_POSTAL()).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { BillingAddressFormVariant::Grid => AddressFormVariant::Grid, BillingAddressFormVariant::Column => AddressFormVariant::Column }))
                        .on_change(move |v: &Vec<String>| address.set(Some(v.clone())))
                )
                .child(
                    text_field().label(copy::BA_EMAIL()).hint(copy::BA_EMAIL_HINT()).variant(TextFieldVariant::Email).size(Size::Small).on_change(move |v: &String| email.set(v.clone()))
                )
        })
    })
}
