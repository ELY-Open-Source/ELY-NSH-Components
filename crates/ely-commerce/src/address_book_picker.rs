//! 0635 AddressBookPicker: the saved addresses as cards to pick one, the default marked, with keys to add another or edit the one picked. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, RadioGroupVariant, StackVariant, button, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AddressBookPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AddressBookPickerProps {
    /// Each address's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each address, on one line.
    #[prop(default)]
    pub addresses: Prop<Vec<SharedString>>,
    /// The default address.
    #[prop(default)]
    pub fallback: Prop<u32>,
    /// The address picked.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Rows or cards.
    #[prop(default)]
    pub variant: Prop<AddressBookPickerVariant>,
}

/// The looks of [`AddressBookPicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AddressBookPickerVariant {
    /// Addresses as cards.
    #[default]
    Card,
    /// Addresses in rows.
    List,
}

/// What a [`AddressBookPicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AddressBookPickerEvent {
    /// An address was picked.
    #[args(index)]
    Change(u32),
    /// A new address was asked for.
    Add,
    /// Editing an address was asked for.
    #[args(index)]
    Edit(u32),
}

/// the saved addresses as cards to pick one, the default marked, with keys to add another or edit the one picked.
#[component]
pub fn AddressBookPicker(props: AddressBookPickerProps, cx: Scope<AddressBookPickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(0u32);
            effect(move || picked.set(props.value.get()));
            stack().variant(StackVariant::Column)
                .child(
                    radio_group().label(copy::AB_LABEL()).items(props.names).hints(props.addresses).value(Prop::bind(move || picked.get()))
                        .meta(Prop::bind(move || (0..props.names.with(|n| n.len())).map(|i| SharedString::from(if i as u32 == props.fallback.get() { copy::AB_DEFAULT() } else { SharedString::default() })).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { AddressBookPickerVariant::Card => RadioGroupVariant::Card, AddressBookPickerVariant::List => RadioGroupVariant::List }))
                        .on_change(move |i: &u32| { picked.set(*i); cx.emit(AddressBookPickerEvent::Change(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::AB_ADD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(AddressBookPickerEvent::Add))
                        )
                        .child(
                            button().label(copy::AB_EDIT()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(AddressBookPickerEvent::Edit(picked.get())))
                        )
                )
        })
    })
}
