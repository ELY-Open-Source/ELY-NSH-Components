//! 0495 PayeePicker: saved payees with their bank under each name, found by typing; a new payee one key below. (compose 4b766c6f)

use ely_nsh_base::{ButtonVariant, ListVariant, Size, StackVariant, button, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PayeePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PayeePickerProps {
    /// Each payee's name.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each payee's bank and masked account.
    #[prop(default)]
    pub banks: Prop<Vec<SharedString>>,
    /// Plain or numbered rows.
    #[prop(default)]
    pub variant: Prop<PayeePickerVariant>,
    /// The rows' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`PayeePicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PayeePickerVariant {
    /// Plain rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`PayeePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PayeePickerEvent {
    /// A payee was picked, by its index among all payees.
    #[args(index)]
    Select(u32),
    /// A new payee was asked for.
    Add,
}

/// saved payees with their bank under each name, found by typing; a new payee one key below.
#[component]
pub fn PayeePicker(props: PayeePickerProps, cx: Scope<PayeePickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let kept = move || props.names.with(|n| n.iter().enumerate().filter(|(_, name)| query.with(|q| name.to_lowercase().contains(&q.to_lowercase()))).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::PP_SEARCH()).placeholder(copy::PP_PLACEHOLDER()).clear(copy::PP_CLEAR()).value(Prop::bind(move || SharedString::from(query.get()))).size(props.size)
                        .on_change(move |q: &String| query.set(q.clone()))
                )
                .child(
                    list().label(copy::PP_LABEL()).empty(copy::PP_EMPTY()).size(props.size)
                        .items(Prop::bind(move || props.names.with(|n| kept().into_iter().map(|i| n[i].clone()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.banks.with(|b| kept().into_iter().map(|i| b.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { PayeePickerVariant::Rows => ListVariant::Rows, PayeePickerVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(PayeePickerEvent::Select(kept().get(*i as usize).copied().unwrap_or_default() as u32)))
                )
                .child(
                    button().label(copy::PP_ADD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(PayeePickerEvent::Add))
                )
        })
    })
}
