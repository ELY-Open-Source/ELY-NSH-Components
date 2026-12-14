//! 1861 UnreadDivider: the line where unread messages begin: a vermilion rule with the count of new messages on it, and a key to mark them read. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, DividerVariant, IndicatorVariant, Size, StackVariant, button, divider, indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`UnreadDivider`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct UnreadDividerProps {
    /// How many messages are unread.
    #[prop(default)]
    pub count: Prop<u32>,
    /// A heavy or dotted rule.
    #[prop(default)]
    pub variant: Prop<UnreadDividerVariant>,
}

/// The looks of [`UnreadDivider`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum UnreadDividerVariant {
    /// A heavy rule.
    #[default]
    Heavy,
    /// A dotted rule.
    Dotted,
}

/// What a [`UnreadDivider`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum UnreadDividerEvent {
    /// The mark-read key was pressed.
    Read,
}

/// the line where unread messages begin: a vermilion rule with the count of new messages on it, and a key to mark them read.
#[component]
pub fn UnreadDivider(props: UnreadDividerProps, cx: Scope<UnreadDividerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    divider().label(Prop::bind(move || SharedString::from(copy::UD_NEW().replace("{n}", &props.count.get().to_string()))))
                        .variant(Prop::bind(move || match props.variant.get() { UnreadDividerVariant::Heavy => DividerVariant::Heavy, UnreadDividerVariant::Dotted => DividerVariant::Dotted }))
                )
                .child(
                    indicator().label(copy::UD_LABEL()).count(props.count).max(99u32).announce(copy::UD_ANNOUNCE()).variant(IndicatorVariant::Count).size(Size::Small)
                )
                .child(
                    button().label(copy::UD_READ()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(UnreadDividerEvent::Read))
                )
        })
    })
}
