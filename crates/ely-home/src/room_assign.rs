//! 1608 RoomAssign: the room a device belongs to, chosen from a list, with a key to make a new room. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, ListBoxVariant, SelectItem, Size, StackVariant, button, list_box, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoomAssign`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoomAssignProps {
    /// The rooms.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// The room chosen, by its index as text.
    #[prop(default)]
    pub room: Prop<SharedString>,
    /// Outline or quiet list.
    #[prop(default)]
    pub variant: Prop<RoomAssignVariant>,
}

/// The looks of [`RoomAssign`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoomAssignVariant {
    /// An outline list.
    #[default]
    Outline,
    /// A quiet list.
    Quiet,
}

/// What a [`RoomAssign`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoomAssignEvent {
    /// Another room was chosen.
    #[args(index)]
    Room(String),
    /// New room was pressed.
    New,
}

/// the room a device belongs to, chosen from a list, with a key to make a new room.
#[component]
pub fn RoomAssign(props: RoomAssignProps, cx: Scope<RoomAssignEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let items = move || props.rooms.with(|d| d.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    list_box().label(copy::RA_LABEL()).items(Prop::bind(items)).value(Prop::bind(move || Some(props.room.get()))).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RoomAssignVariant::Outline => ListBoxVariant::Outline, RoomAssignVariant::Quiet => ListBoxVariant::Quiet }))
                        .on_change(move |v: &String| cx.emit(RoomAssignEvent::Room(v.clone())))
                )
                .child(
                    button().label(copy::RA_NEW()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(RoomAssignEvent::New))
                )
        })
    })
}
