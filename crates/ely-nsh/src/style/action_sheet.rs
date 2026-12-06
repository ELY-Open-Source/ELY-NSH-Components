//! ActionSheet: a bottom sheet of full-width actions under a title.

use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    dialog::{DialogVariant, dialog},
    scroll_area::scroll_area,
    tokens::Size,
};

/// The props of [`ActionSheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ActionSheetProps {
    /// Shown while true; the app owns it and hears `onClose`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// What the actions act on, read first.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The actions' words, top to bottom.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
}

/// The events of an [`ActionSheet`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ActionSheetEvent {
    /// An action was chosen, by its place from 0; set `open` false.
    Choose(u32),
    /// The close button, the backdrop, a swipe down, Escape or the back button asked it to close.
    Close,
}

/// The library's Sheet with one 48pt (Large button) row per action; a list taller than the sheet scrolls.
#[component]
pub fn ActionSheet(props: ActionSheetProps, cx: Scope<ActionSheetEvent>) -> impl IntoElement {
    dialog()
        .open(props.open)
        .title(props.title)
        .variant(DialogVariant::Sheet)
        .on_close(move || cx.emit(ActionSheetEvent::Close))
        .child(
            scroll_area()
                .label(props.title)
                .child(view().flex_col().gap(px(4.0)).child(each(
                    move || {
                        props
                            .actions
                            .get()
                            .into_iter()
                            .enumerate()
                            .collect::<Vec<_>>()
                    },
                    |(i, a)| (*i, a.clone()),
                    move |entry: ReadSignal<(usize, SharedString)>, _| {
                        button()
                            .label(move || entry.get().1)
                            .variant(ButtonVariant::Ghost)
                            .size(Size::Large)
                            .on_press(move || {
                                cx.emit(ActionSheetEvent::Choose(entry.get_untracked().0 as u32))
                            })
                    },
                ))),
        )
}
