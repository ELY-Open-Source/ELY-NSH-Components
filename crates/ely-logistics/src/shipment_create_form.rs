//! 0703 ShipmentCreateForm: a new shipment in sections: who sends it, who gets it, the parcel's weight in a unit that cycles and the service, created with one key. (compose ad5a89da)

use ely_nsh_base::{AddressFormVariant, FormSectionVariant, FormVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, address_form, form, form_section, number_field, radio_group};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShipmentCreateForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShipmentCreateFormProps {
    /// The countries shipped between.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// The services on offer.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// A line under each service: its speed and price.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// Ruled or card sections.
    #[prop(default)]
    pub variant: Prop<ShipmentCreateFormVariant>,
}

/// The looks of [`ShipmentCreateForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShipmentCreateFormVariant {
    /// Ruled sections.
    #[default]
    Rule,
    /// Card sections.
    Card,
}

/// What a [`ShipmentCreateForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShipmentCreateFormEvent {
    /// The shipment was created.
    #[args(sender, recipient, service, weight)]
    Create(String, String, u32, f64),
}

/// a new shipment in sections: who sends it, who gets it, the parcel's weight in a unit that cycles and the service, created with one key.
#[component]
pub fn ShipmentCreateForm(props: ShipmentCreateFormProps, cx: Scope<ShipmentCreateFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let from = signal(Vec::<String>::new());
            let to = signal(Vec::<String>::new());
            let service = signal(0u32);
            let weight = signal(1.0f64);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let look = move || match props.variant.get() { ShipmentCreateFormVariant::Rule => FormSectionVariant::Rule, ShipmentCreateFormVariant::Card => FormSectionVariant::Card };
            form().title(copy::SC_TITLE()).submit(copy::SC_CREATE()).variant(FormVariant::Bare)
                .on_submit(move || cx.emit(ShipmentCreateFormEvent::Create(from.get().join(", "), to.get().join(", "), service.get(), weight.get())))
                .child(
                    form_section().title(copy::SC_FROM()).index(copy::SC_ONE()).expanded(true).expand(copy::SC_EXPAND()).collapse(copy::SC_COLLAPSE()).variant(Prop::bind(look))
                        .child(
                            address_form().title(copy::SC_SENDER()).labels(split(copy::SC_FIELDS())).countries(props.countries).variant(AddressFormVariant::Grid).on_change(move |v: &Vec<String>| from.set(v.clone()))
                        )
                )
                .child(
                    form_section().title(copy::SC_TO()).index(copy::SC_TWO()).expanded(true).expand(copy::SC_EXPAND()).collapse(copy::SC_COLLAPSE()).variant(Prop::bind(look))
                        .child(
                            address_form().title(copy::SC_RECIPIENT()).labels(split(copy::SC_FIELDS())).countries(props.countries).variant(AddressFormVariant::Grid).on_change(move |v: &Vec<String>| to.set(v.clone()))
                        )
                )
                .child(
                    form_section().title(copy::SC_PARCEL()).index(copy::SC_THREE()).expanded(true).expand(copy::SC_EXPAND()).collapse(copy::SC_COLLAPSE()).variant(Prop::bind(look))
                        .child(
                            number_field().label(copy::SC_WEIGHT()).value(Prop::bind(move || weight.get())).units(split(copy::SC_UNITS())).range(NumberRange::new(0.1, 1000.0, 0.1)).variant(NumberFieldVariant::Unit)
                                .on_change(move |x: &f64| weight.set(*x))
                        )
                        .child(
                            radio_group().label(copy::SC_SERVICE()).items(props.services).hints(props.hints).value(Prop::bind(move || service.get())).variant(RadioGroupVariant::Card).on_change(move |i: &u32| service.set(*i))
                        )
                )
        })
    })
}
