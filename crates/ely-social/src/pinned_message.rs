//! 1860 PinnedMessage: the pinned messages at the top of a chat: a pin, which of them is shown, its author and line, a press that steps to the next, and an unpin key. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, DividerVariant, IconButtonVariant, IconGlyph, IconVariant, Size, StackVariant, button, divider, icon, icon_button, label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PinnedMessage`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PinnedMessageProps {
    /// Each pinned message's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The pinned messages.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// A banner or a rail.
    #[prop(default)]
    pub variant: Prop<PinnedMessageVariant>,
}

/// The looks of [`PinnedMessage`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PinnedMessageVariant {
    /// A rule under it.
    #[default]
    Rule,
    /// A rail beside it.
    Rail,
}

/// What a [`PinnedMessage`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PinnedMessageEvent {
    /// The shown message was opened.
    #[args(message)]
    Jump(u32),
    /// The shown message was unpinned.
    #[args(message)]
    Unpin(u32),
}

/// the pinned messages at the top of a chat: a pin, which of them is shown, its author and line, a press that steps to the next, and an unpin key.
#[component]
pub fn PinnedMessage(props: PinnedMessageProps, cx: Scope<PinnedMessageEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0u32);
            let n = move || props.messages.with(|m| m.len() as u32).max(1);
            stack().variant(StackVariant::Row)
                .child(
                    icon().glyph(IconGlyph::Pin).variant(IconVariant::Accent).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            label().text(Prop::bind(move || props.authors.with(|a| a.get(at.get() as usize).cloned().unwrap_or_default())))
                                .note(Prop::bind(move || SharedString::from(copy::PM_OF().replace("{i}", &(at.get() + 1).to_string()).replace("{n}", &n().to_string()))))
                        )
                        .child(
                            button().variant(ButtonVariant::Link).size(Size::Small)
                                .label(Prop::bind(move || props.messages.with(|m| m.get(at.get() as usize).map(|s| SharedString::from(s.chars().take(60).collect::<String>())).unwrap_or_default())))
                                .on_press(move || { cx.emit(PinnedMessageEvent::Jump(at.get_untracked())); at.update(|a| *a = (*a + 1) % n()) })
                        )
                )
                .child(
                    divider().variant(Prop::bind(move || match props.variant.get() { PinnedMessageVariant::Rule => DividerVariant::Rule, PinnedMessageVariant::Rail => DividerVariant::Vertical }))
                )
                .child(
                    icon_button().glyph(IconGlyph::Close).label(copy::PM_UNPIN()).variant(IconButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(PinnedMessageEvent::Unpin(at.get_untracked())))
                )
        })
    })
}
