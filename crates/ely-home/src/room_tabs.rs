//! 1522 RoomTabs: the rooms as tabs over a line on each room, with a count of its devices on in the strip above. (compose 7fde77d6)

use ely_nsh_base::{Size, StackVariant, TabsVariant, segmented_nav, stack, tabs};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoomTabs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoomTabsProps {
    /// The rooms.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// The devices on in each room.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// A line on each room.
    #[prop(default)]
    pub summaries: Prop<Vec<SharedString>>,
    /// The room shown.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Underline or folder tabs.
    #[prop(default)]
    pub variant: Prop<RoomTabsVariant>,
}

/// The looks of [`RoomTabs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoomTabsVariant {
    /// Underline tabs.
    #[default]
    Underline,
    /// Folder tabs.
    Folder,
}

/// What a [`RoomTabs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoomTabsEvent {
    /// Another room was chosen.
    #[args(index)]
    Change(u32),
}

/// the rooms as tabs over a line on each room, with a count of its devices on in the strip above.
#[component]
pub fn RoomTabs(props: RoomTabsProps, cx: Scope<RoomTabsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let current = signal(props.current.get_untracked());
            effect(move || current.set(props.current.get()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::RT_LABEL()).items(props.rooms).counts(props.counts).current(Prop::bind(move || current.get())).size(Size::Small)
                        .on_change(move |i: &u32| { current.set(*i); cx.emit(RoomTabsEvent::Change(*i)) })
                )
                .child(
                    tabs().label(copy::RT_TABS()).tabs(props.rooms).panels(props.summaries).current(Prop::bind(move || current.get()))
                        .variant(Prop::bind(move || match props.variant.get() { RoomTabsVariant::Underline => TabsVariant::Underline, RoomTabsVariant::Folder => TabsVariant::Folder }))
                        .on_change(move |i: &u32| { current.set(*i); cx.emit(RoomTabsEvent::Change(*i)) })
                )
        })
    })
}
