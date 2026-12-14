//! 1647 RecentDestinations: places driven to lately, each a row that slides to pin, share or delete it. (compose eaaaed5c)

use ely_nsh_base::{ButtonVariant, HeadingVariant, Size, StackVariant, SwipeActionsVariant, button, heading, stack, swipe_actions};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecentDestinations`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecentDestinationsProps {
    /// The places, newest first.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Each place's address.
    #[prop(default)]
    pub addresses: Prop<Vec<SharedString>>,
    /// Solid or plate keys.
    #[prop(default)]
    pub variant: Prop<RecentDestinationsVariant>,
}

/// The looks of [`RecentDestinations`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecentDestinationsVariant {
    /// Solid keys.
    #[default]
    Solid,
    /// Plate keys.
    Plates,
}

/// What a [`RecentDestinations`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RecentDestinationsEvent {
    /// A place was pinned.
    #[args(place)]
    Pin(u32),
    /// A place was shared.
    #[args(place)]
    Share(u32),
    /// A place was deleted.
    #[args(place)]
    Delete(u32),
    /// Clear all was pressed.
    Clear,
}

/// places driven to lately, each a row that slides to pin, share or delete it.
#[component]
pub fn RecentDestinations(props: RecentDestinationsProps, cx: Scope<RecentDestinationsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::RX_LABEL()).variant(HeadingVariant::Section)
                        )
                        .child(
                            button().label(copy::RX_CLEAR()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(RecentDestinationsEvent::Clear))
                        )
                )
                .child(
                    swipe_actions().label(copy::RX_LABEL()).titles(props.places).details(props.addresses).labels(split(copy::RX_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { RecentDestinationsVariant::Solid => SwipeActionsVariant::Solid, RecentDestinationsVariant::Plates => SwipeActionsVariant::Plates }))
                        .on_pin(move |i: &u32| cx.emit(RecentDestinationsEvent::Pin(*i)))
                        .on_export(move |i: &u32| cx.emit(RecentDestinationsEvent::Share(*i)))
                        .on_delete(move |i: &u32| cx.emit(RecentDestinationsEvent::Delete(*i)))
                )
        })
    })
}
