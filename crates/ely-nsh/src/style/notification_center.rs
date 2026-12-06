//! NotificationCenter: a titled list of notifications, newest first, with Clear all; each entry's dismiss shows on intent.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    alert::{AlertVariant, alert},
    button::{ButtonVariant, button},
    tokens::{SPACE_SMALL, Size},
    typography::{body, title},
};
use crate::copy;

/// One entry of a [`NotificationCenter`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct NotificationItem {
    /// What happened, bold.
    pub title: SharedString,
    /// Its detail, light.
    pub body: SharedString,
    /// When, in monospace (`2m`).
    pub time: SharedString,
}

/// The props of [`NotificationCenter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NotificationCenterProps {
    /// The entries, newest first.
    #[prop(default)]
    pub items: Prop<Vec<NotificationItem>>,
}

/// The events of a [`NotificationCenter`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NotificationCenterEvent {
    /// An entry's dismiss was pressed, by its place from 0.
    Dismiss(u32),
    /// Clear all was pressed.
    Clear,
}

/// Notification entries under the Notifications title; with none, it says so.
#[component]
pub fn NotificationCenter(
    props: NotificationCenterProps,
    cx: Scope<NotificationCenterEvent>,
) -> impl IntoElement {
    let empty = move || props.items.with(|i| i.is_empty());
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(SharedString::from(copy::NOTIFICATION_CENTER))
        .child(
            view()
                .flex_row()
                .items_center()
                .child(
                    title(SharedString::from(copy::NOTIFICATION_CENTER))
                        .role(AccessibilityRole::Header)
                        .flex_1(),
                )
                .child(when(
                    move || !empty(),
                    move || {
                        button()
                            .label(SharedString::from(copy::NOTIFICATION_CLEAR))
                            .variant(ButtonVariant::Ghost)
                            .size(Size::Small)
                            .on_press(move || cx.emit(NotificationCenterEvent::Clear))
                    },
                )),
        )
        .child(when(empty, move || {
            body(SharedString::from(copy::NOTIFICATION_EMPTY))
                .text_color(move || theme().muted_foreground)
        }))
        .child(each(
            move || {
                props
                    .items
                    .get()
                    .into_iter()
                    .enumerate()
                    .collect::<Vec<_>>()
            },
            |(i, n)| (*i, n.title.clone(), n.time.clone()),
            move |entry: ReadSignal<(usize, NotificationItem)>, _| {
                alert()
                    .variant(AlertVariant::Notification)
                    .title(move || entry.get().1.title)
                    .message(move || entry.get().1.body)
                    .time(move || entry.get().1.time)
                    .on_dismiss(move || {
                        cx.emit(NotificationCenterEvent::Dismiss(
                            entry.get_untracked().0 as u32,
                        ))
                    })
            },
        ))
}
