//! 1099 DeactivateUserDialog: deactivating a member: what it does, who receives their work, a tick to confirm, and a key held down to carry it out. (compose 3f0af7ff)

use ely_nsh_base::{DialogVariant, HoldButtonVariant, SelectItem, Size, checkbox, combobox, dialog, hold_button, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeactivateUserDialog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeactivateUserDialogProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The member.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Who can receive their work.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// An erase or emergency hold key.
    #[prop(default)]
    pub variant: Prop<DeactivateUserDialogVariant>,
}

/// The looks of [`DeactivateUserDialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeactivateUserDialogVariant {
    /// An erase key.
    #[default]
    Erase,
    /// An emergency key.
    Emergency,
}

/// What a [`DeactivateUserDialog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeactivateUserDialogEvent {
    /// The member was deactivated and their work given to someone.
    #[args(heir)]
    Deactivate(u32),
    /// The dialog was closed.
    Cancel,
}

/// deactivating a member: what it does, who receives their work, a tick to confirm, and a key held down to carry it out.
#[component]
pub fn DeactivateUserDialog(props: DeactivateUserDialogProps, cx: Scope<DeactivateUserDialogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let heir = signal(None::<SharedString>);
            let sure = signal(false);
            dialog().open(props.open).title(Prop::bind(move || SharedString::from(copy::DU_TITLE().replace("{name}", &props.name.get())))).variant(DialogVariant::Destructive).on_close(move || cx.emit(DeactivateUserDialogEvent::Cancel))
                .child(
                    text().text(copy::DU_BODY())
                )
                .child(
                    combobox().label(copy::DU_HEIR()).items(Prop::bind(move || props.people.get().into_iter().enumerate().map(|(i, p)| SelectItem::new(i.to_string(), p)).collect::<Vec<_>>())).value(Prop::bind(move || heir.get())).placeholder(copy::DU_PICK()).empty(copy::DU_NONE()).size(Size::Small)
                        .on_change(move |v: &String| heir.set(Some(v.clone().into())))
                )
                .child(
                    checkbox().label(copy::DU_SURE()).size(Size::Small).on_change(move |v: &bool| sure.set(*v))
                )
                .child(
                    hold_button().label(copy::DU_HOLD()).disabled(Prop::bind(move || !sure.get() || heir.get().is_none()))
                        .variant(Prop::bind(move || match props.variant.get() { DeactivateUserDialogVariant::Erase => HoldButtonVariant::Erase, DeactivateUserDialogVariant::Emergency => HoldButtonVariant::Emergency }))
                        .on_confirm(move || cx.emit(DeactivateUserDialogEvent::Deactivate(heir.get().and_then(|h| h.parse().ok()).unwrap_or(0))))
                )
        })
    })
}
