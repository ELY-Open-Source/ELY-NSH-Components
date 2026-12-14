//! 1666 ContactsList: contacts from the phone, filtered as a name is typed, a press calls. (compose eaaaed5c)

use ely_nsh_base::{ListVariant, StackVariant, list, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContactsList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContactsListProps {
    /// The contacts.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each contact's number.
    #[prop(default)]
    pub numbers: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<ContactsListVariant>,
}

/// The looks of [`ContactsList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContactsListVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`ContactsList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContactsListEvent {
    /// A contact was pressed, by index in the full list.
    #[args(contact)]
    Call(u32),
}

/// contacts from the phone, filtered as a name is typed, a press calls.
#[component]
pub fn ContactsList(props: ContactsListProps, cx: Scope<ContactsListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(SharedString::default());
            let shown = move || props.names.with(|n| n.iter().enumerate().filter(|(_, x)| x.to_lowercase().contains(&query.get().to_lowercase())).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::CL_SEARCH()).value(Prop::bind(move || query.get())).placeholder(copy::CL_PLACEHOLDER()).clear(copy::CL_CLEAR()).on_change(move |q: &String| query.set(q.clone().into()))
                )
                .child(
                    list().label(copy::CL_LABEL()).empty(copy::CL_EMPTY())
                        .items(Prop::bind(move || shown().into_iter().map(|i| props.names.with(|n| n[i].clone())).collect::<Vec<_>>()))
                        .descriptions(Prop::bind(move || shown().into_iter().map(|i| props.numbers.with(|n| n.get(i).cloned().unwrap_or_default())).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { ContactsListVariant::Rows => ListVariant::Rows, ContactsListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| { let all = shown(); cx.emit(ContactsListEvent::Call(all[*i as usize] as u32)) })
                )
        })
    })
}
