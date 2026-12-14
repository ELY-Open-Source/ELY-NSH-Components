//! 1795 RoomSelector: choosing a room: a tab per room type with what it has, the price a night for the tab shown, and a key to reserve it. (compose f117ead0)

use ely_nsh_base::{ButtonVariant, StackVariant, TabsVariant, button, number_display, stack, tabs};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RoomSelector`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RoomSelectorProps {
    /// The room types.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// What each room has.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Each room's price a night.
    #[prop(default)]
    pub prices: Prop<Vec<f64>>,
    /// The room shown.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Underline or folder tabs.
    #[prop(default)]
    pub variant: Prop<RoomSelectorVariant>,
}

/// The looks of [`RoomSelector`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RoomSelectorVariant {
    /// Underline tabs.
    #[default]
    Underline,
    /// Folder tabs.
    Folder,
}

/// What a [`RoomSelector`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RoomSelectorEvent {
    /// Reserve was pressed for the room shown.
    #[args(room)]
    Reserve(u32),
}

/// choosing a room: a tab per room type with what it has, the price a night for the tab shown, and a key to reserve it.
#[component]
pub fn RoomSelector(props: RoomSelectorProps, cx: Scope<RoomSelectorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let shown = signal(props.value.get_untracked());
            effect(move || shown.set(props.value.get()));
            stack().variant(StackVariant::Column)
                .child(
                    tabs().label(copy::RS_LABEL()).tabs(props.rooms).panels(props.details).current(Prop::bind(move || shown.get()))
                        .variant(Prop::bind(move || match props.variant.get() { RoomSelectorVariant::Underline => TabsVariant::Underline, RoomSelectorVariant::Folder => TabsVariant::Folder }))
                        .on_change(move |i: &u32| shown.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::RS_NIGHT()).value(Prop::bind(move || props.prices.with(|p| p.get(shown.get() as usize).copied().unwrap_or(0.0)))).decimals(0u32).unit(copy::RS_CURRENCY())
                        )
                        .child(
                            button().label(copy::RS_RESERVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(RoomSelectorEvent::Reserve(shown.get_untracked())))
                        )
                )
        })
    })
}
