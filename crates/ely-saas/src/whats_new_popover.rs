//! 1142 WhatsNewPopover: news since the last visit: a key with a count of unseen items that opens a pane of the latest changes with their dates, marks them seen, and links to the full list. (compose 3f0af7ff)

use ely_nsh_base::{IndicatorVariant, ListVariant, PopoverVariant, Size, StackVariant, indicator, link, list, popover, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WhatsNewPopover`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WhatsNewPopoverProps {
    /// The latest changes.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// When each shipped.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// How many are new to this user.
    #[prop(default)]
    pub unseen: Prop<u32>,
    /// A card or ink pane.
    #[prop(default)]
    pub variant: Prop<WhatsNewPopoverVariant>,
}

/// The looks of [`WhatsNewPopover`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WhatsNewPopoverVariant {
    /// A card.
    #[default]
    Card,
    /// Ink.
    Ink,
}

/// What a [`WhatsNewPopover`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WhatsNewPopoverEvent {
    /// The pane was opened.
    Seen,
    /// A change was opened.
    #[args(change)]
    Open(u32),
    /// The full list was asked for.
    All,
}

/// news since the last visit: a key with a count of unseen items that opens a pane of the latest changes with their dates, marks them seen, and links to the full list.
#[component]
pub fn WhatsNewPopover(props: WhatsNewPopoverProps, cx: Scope<WhatsNewPopoverEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    indicator().label(copy::WN_COUNT()).count(props.unseen).max(9).announce(copy::WN_ANNOUNCE()).variant(IndicatorVariant::Count).size(Size::Small)
                )
                .child(
                    popover().trigger(copy::WN_OPEN()).title(copy::WN_TITLE()).close(copy::WN_CLOSE())
                        .variant(Prop::bind(move || match props.variant.get() { WhatsNewPopoverVariant::Card => PopoverVariant::Card, WhatsNewPopoverVariant::Ink => PopoverVariant::Ink }))
                        .on_toggle(move |v: &bool| { if *v { cx.emit(WhatsNewPopoverEvent::Seen) } })
                        .child(
                            list().label(copy::WN_LABEL()).items(props.titles).descriptions(props.dates).empty(copy::WN_NONE()).variant(ListVariant::Index).size(Size::Small).on_select(move |i: &u32| cx.emit(WhatsNewPopoverEvent::Open(*i)))
                        )
                        .child(
                            link().text(copy::WN_ALL()).href("#").on_press(move || cx.emit(WhatsNewPopoverEvent::All))
                        )
                )
        })
    })
}
