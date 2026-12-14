//! 1100 GroupMapping: identity provider groups matched to roles: a row per group with the role it grants, and a row to map another group. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, CodeVariant, FieldSetVariant, IconGlyph, IconVariant, SelectItem, Size, StackVariant, button, code, field_set, icon, select, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`GroupMapping`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GroupMappingProps {
    /// The provider's groups.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// The roles that can be granted.
    #[prop(default)]
    pub roles: Prop<Vec<SharedString>>,
    /// The role each group grants.
    #[prop(default)]
    pub mapped: Prop<Vec<u32>>,
    /// A framed or railed set.
    #[prop(default)]
    pub variant: Prop<GroupMappingVariant>,
}

/// The looks of [`GroupMapping`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GroupMappingVariant {
    /// A frame.
    #[default]
    Frame,
    /// A rail.
    Rail,
}

/// What a [`GroupMapping`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GroupMappingEvent {
    /// A group's role changed.
    #[args(group, role)]
    Map(u32, u32),
    /// Another group was mapped.
    #[args(group, role)]
    Add(String, u32),
}

/// identity provider groups matched to roles: a row per group with the role it grants, and a row to map another group.
#[component]
pub fn GroupMapping(props: GroupMappingProps, cx: Scope<GroupMappingEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let fresh = signal(String::new());
            let fresh_role = signal(None::<SharedString>);
            let items = move || props.roles.get().into_iter().enumerate().map(|(i, r)| SelectItem::new(i.to_string(), r)).collect::<Vec<_>>();
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.groups.get().into_iter().enumerate().map(|(g, name)| stack().variant(StackVariant::Row)
                .child(code().text(name.clone()).variant(CodeVariant::Muted)).child(icon().glyph(IconGlyph::ArrowRight).variant(IconVariant::Muted).size(Size::Small))
                .child(select().label(SharedString::from(copy::GM_ROLE_FOR().replace("{group}", &name))).items(items()).value(props.mapped.with(|m| m.get(g).map(|r| SharedString::from(r.to_string())))).placeholder(copy::GM_PICK()).size(Size::Small)
                    .on_change(move |v: &String| { if let Ok(r) = v.parse() { cx.emit(GroupMappingEvent::Map(g as u32, r)) } })))).into_element());
            field_set().legend(copy::GM_TITLE()).note(copy::GM_NOTE())
                .variant(Prop::bind(move || match props.variant.get() { GroupMappingVariant::Frame => FieldSetVariant::Frame, GroupMappingVariant::Rail => FieldSetVariant::Rail }))
                .child(
                    rows
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::GM_GROUP()).placeholder(copy::GM_GROUP_HINT()).size(Size::Small).on_change(move |v: &String| fresh.set(v.clone()))
                        )
                        .child(
                            select().label(copy::GM_ROLE()).items(Prop::bind(items)).value(Prop::bind(move || fresh_role.get())).placeholder(copy::GM_PICK()).size(Size::Small).on_change(move |v: &String| fresh_role.set(Some(v.clone().into())))
                        )
                        .child(
                            button().label(copy::GM_ADD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(GroupMappingEvent::Add(fresh.get(), fresh_role.get().and_then(|r| r.parse().ok()).unwrap_or(0))))
                        )
                )
        })
    })
}
