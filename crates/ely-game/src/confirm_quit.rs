//! 2107 ConfirmQuit: asking before quitting: what will be lost since the last save, a key to quit anyway and one to stay. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, DialogVariant, Size, StackVariant, button, caption, dialog, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConfirmQuit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConfirmQuitProps {
    /// Whether it shows.
    #[prop(default)]
    pub open: Prop<bool>,
    /// How long since the last save.
    #[prop(default)]
    pub since: Prop<SharedString>,
    /// A plain or danger dialog.
    #[prop(default)]
    pub variant: Prop<ConfirmQuitVariant>,
}

/// The looks of [`ConfirmQuit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConfirmQuitVariant {
    /// A plain dialog.
    #[default]
    Confirm,
    /// A danger dialog.
    Danger,
}

/// What a [`ConfirmQuit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConfirmQuitEvent {
    /// Quit was confirmed.
    Quit,
    /// The player stayed.
    Stay,
}

/// asking before quitting: what will be lost since the last save, a key to quit anyway and one to stay.
#[component]
pub fn ConfirmQuit(props: ConfirmQuitProps, cx: Scope<ConfirmQuitEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            dialog().open(props.open).title(copy::CQ_TITLE()).size(Size::Small).on_close(move || cx.emit(ConfirmQuitEvent::Stay))
                .variant(Prop::bind(move || match props.variant.get() { ConfirmQuitVariant::Confirm => DialogVariant::Outline, ConfirmQuitVariant::Danger => DialogVariant::Destructive }))
                .child(
                    caption().variant(CaptionVariant::Note)
                        .text(Prop::bind(move || SharedString::from(if props.since.with(|s| s.is_empty()) { copy::CQ_SAVED().to_string() } else { copy::CQ_BODY().replace("{time}", &props.since.get()) })))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CQ_STAY()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ConfirmQuitEvent::Stay))
                        )
                        .child(
                            button().label(copy::CQ_QUIT()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ConfirmQuitEvent::Quit))
                        )
                )
        })
    })
}
