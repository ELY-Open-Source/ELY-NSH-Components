//! 0659 ServiceChatEntry: the way into a chat with the shop: a key with a lamp for whether anyone is on, the wait, and a popover of topics to start from. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, PopoverVariant, Size, StackVariant, StatusDotVariant, TextVariant, button, popover, stack, status_dot, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ServiceChatEntry`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ServiceChatEntryProps {
    /// How many agents are on now.
    #[prop(default)]
    pub agents: Prop<u32>,
    /// The wait, as the caller writes it.
    #[prop(default)]
    pub wait: Prop<SharedString>,
    /// The topics to start a chat from.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// A card or ink popover.
    #[prop(default)]
    pub variant: Prop<ServiceChatEntryVariant>,
}

/// The looks of [`ServiceChatEntry`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ServiceChatEntryVariant {
    /// A card popover.
    #[default]
    Card,
    /// An ink popover.
    Ink,
}

/// What a [`ServiceChatEntry`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ServiceChatEntryEvent {
    /// A chat was started on a topic.
    #[args(topic)]
    Start(u32),
}

/// the way into a chat with the shop: a key with a lamp for whether anyone is on, the wait, and a popover of topics to start from.
#[component]
pub fn ServiceChatEntry(props: ServiceChatEntryProps, cx: Scope<ServiceChatEntryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let topics = dynamic(move || stack().variant(StackVariant::Column).children(props.topics.get().into_iter().enumerate().map(|(i, t)|
                button().label(t).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ServiceChatEntryEvent::Start(i as u32))))).into_element());
            stack().variant(StackVariant::Row)
                .child(
                    status_dot().label(Prop::bind(move || SharedString::from(if props.agents.get() > 0 { copy::CE_ONLINE() } else { copy::CE_OFFLINE() })))
                        .variant(Prop::bind(move || if props.agents.get() > 0 { StatusDotVariant::Online } else { StatusDotVariant::Offline }))
                )
                .child(
                    popover().trigger(copy::CE_OPEN()).title(copy::CE_TITLE()).close(copy::CE_CLOSE())
                        .variant(Prop::bind(move || match props.variant.get() { ServiceChatEntryVariant::Card => PopoverVariant::Card, ServiceChatEntryVariant::Ink => PopoverVariant::Ink }))
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::CE_WAIT().replace("{wait}", &props.wait.get()))))
                        )
                        .child(
                            topics
                        )
                )
        })
    })
}
