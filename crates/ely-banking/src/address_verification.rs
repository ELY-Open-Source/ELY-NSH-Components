//! 0573 AddressVerification: proving an address: the address typed in its fields, a recent bill or statement attached as proof. (compose e926d1c2)

use ely_nsh_base::{AddressFormVariant, CalloutVariant, FileUploadVariant, StackVariant, address_form, callout, file_upload, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AddressVerification`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AddressVerificationProps {
    /// The countries to choose from.
    #[prop(default)]
    pub countries: Prop<Vec<SharedString>>,
    /// The address to start with: street, city, region, postal code, country.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The proof attached.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Grid or column fields.
    #[prop(default)]
    pub variant: Prop<AddressVerificationVariant>,
}

/// The looks of [`AddressVerification`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AddressVerificationVariant {
    /// Fields in a grid.
    #[default]
    Grid,
    /// Fields in a column.
    Column,
}

/// What a [`AddressVerification`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AddressVerificationEvent {
    /// The address changed.
    #[args(address)]
    Change(Vec<String>),
    /// Attaching proof was asked for.
    Proof,
}

/// proving an address: the address typed in its fields, a recent bill or statement attached as proof.
#[component]
pub fn AddressVerification(props: AddressVerificationProps, cx: Scope<AddressVerificationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    address_form().title(copy::AV_TITLE()).labels(split(copy::AV_FIELDS())).countries(props.countries).error(copy::AV_POSTAL()).value(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { AddressVerificationVariant::Grid => AddressFormVariant::Grid, AddressVerificationVariant::Column => AddressFormVariant::Column }))
                        .on_change(move |v: &Vec<String>| cx.emit(AddressVerificationEvent::Change(v.clone())))
                )
                .child(
                    callout().title(copy::AV_PROOF()).body(copy::AV_PROOF_BODY()).variant(CalloutVariant::Note)
                )
                .child(
                    file_upload().label(copy::AV_ATTACH()).files(props.files).limit(10485760.0).labels(ely_nsh_base::copy::parts_n(copy::AV_UPLOAD(), 7).into_iter().map(SharedString::from).collect::<Vec<_>>()).variant(FileUploadVariant::Field)
                        .on_choose(move || cx.emit(AddressVerificationEvent::Proof))
                )
        })
    })
}
