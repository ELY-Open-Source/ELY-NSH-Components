//! 1085 RoleEditor: one role's definition: its name edited in place, what it is for, and the permissions it grants ticked by area, saved with a key. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, InlineEditVariant, Size, StackVariant, button, checkbox_group, inline_edit, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoleEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoleEditorProps {
    /// The role's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Every permission.
    #[prop(default)]
    pub permissions: Prop<Vec<SharedString>>,
    /// The area each permission belongs to.
    #[prop(default)]
    pub areas: Prop<Vec<SharedString>>,
    /// The permissions it grants.
    #[prop(default)]
    pub granted: Prop<Vec<u32>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<RoleEditorVariant>,
}

/// The looks of [`RoleEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoleEditorVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`RoleEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoleEditorEvent {
    /// The role was saved.
    #[args(name, purpose, granted)]
    Save(String, String, Vec<u32>),
}

/// one role's definition: its name edited in place, what it is for, and the permissions it grants ticked by area, saved with a key.
#[component]
pub fn RoleEditor(props: RoleEditorProps, cx: Scope<RoleEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(None::<String>);
            let purpose = signal(String::new());
            let ticked = signal(None::<Vec<u32>>);
            let granted = move || ticked.get().unwrap_or_else(|| props.granted.get());
            stack().variant(StackVariant::Column)
                .child(
                    inline_edit().value(props.name).label(copy::RE_NAME()).placeholder(copy::RE_NAME_HINT()).variant(InlineEditVariant::Title).on_commit(move |v: &String| name.set(Some(v.clone())))
                )
                .child(
                    text_area().label(copy::RE_PURPOSE()).placeholder(copy::RE_PURPOSE_HINT()).max(160).on_change(move |v: &String| purpose.set(v.clone()))
                )
                .child(
                    checkbox_group().label(copy::RE_GRANTS()).items(props.permissions).hints(props.areas).size(Size::Small)
                        .value(Prop::bind(move || props.permissions.with(|p| granted().into_iter().filter_map(|i| p.get(i as usize).cloned()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { RoleEditorVariant::List => CheckboxGroupVariant::List, RoleEditorVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| ticked.set(Some(props.permissions.with(|p| p.iter().enumerate().filter(|(_, x)| v.iter().any(|s| s.as_str() == x.as_ref())).map(|(i, _)| i as u32).collect()))))
                )
                .child(
                    button().label(copy::RE_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(RoleEditorEvent::Save(name.get().unwrap_or_else(|| props.name.get().to_string()), purpose.get(), granted())))
                )
        })
    })
}
