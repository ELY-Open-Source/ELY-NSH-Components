//! 0511 AddPayeeForm: a new payee: name, account and routing numbers in their masks, saved as a favourite if ticked. (compose e926d1c2)

use ely_nsh_base::{FormVariant, Size, checkbox, form, masked_input, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AddPayeeForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AddPayeeFormProps {
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<AddPayeeFormVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`AddPayeeForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AddPayeeFormVariant {
    /// A sheet with a header rule.
    #[default]
    Sheet,
    /// Fields only.
    Bare,
}

/// What a [`AddPayeeForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AddPayeeFormEvent {
    /// The payee was saved.
    #[args(name, account, routing, favourite)]
    Submit(String, String, String, bool),
}

/// a new payee: name, account and routing numbers in their masks, saved as a favourite if ticked.
#[component]
pub fn AddPayeeForm(props: AddPayeeFormProps, cx: Scope<AddPayeeFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            let account = signal(String::new());
            let routing = signal(String::new());
            let favourite = signal(false);
            let short = move || name.with(String::is_empty) || account.with(|a| a.len() < 8) || routing.with(|r| r.len() < 9);
            form().title(copy::AP_TITLE()).submit(copy::AP_SAVE())
                .invalid(Prop::bind(short)).message(Prop::bind(move || SharedString::from(if short() { copy::AP_MISSING() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { AddPayeeFormVariant::Sheet => FormVariant::Sheet, AddPayeeFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(AddPayeeFormEvent::Submit(name.get(), account.get(), routing.get(), favourite.get())))
                .child(
                    text_field().label(copy::AP_NAME()).value(Prop::bind(move || SharedString::from(name.get()))).size(props.size)
                        .on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    masked_input().label(copy::AP_ACCOUNT()).mask(copy::AP_ACCOUNT_MASK()).hint(copy::AP_ACCOUNT_HINT()).value(Prop::bind(move || SharedString::from(account.get()))).size(props.size)
                        .on_change(move |v: &String| account.set(v.clone()))
                )
                .child(
                    masked_input().label(copy::AP_ROUTING()).mask(copy::AP_ROUTING_MASK()).hint(copy::AP_ROUTING_HINT()).value(Prop::bind(move || SharedString::from(routing.get()))).size(props.size)
                        .on_change(move |v: &String| routing.set(v.clone()))
                )
                .child(
                    checkbox().label(copy::AP_FAVOURITE()).hint(copy::AP_FAVOURITE_HINT()).checked(Prop::bind(move || favourite.get())).size(props.size)
                        .on_change(move |v: &bool| favourite.set(*v))
                )
        })
    })
}
