//! 1879 ContentWarning: a post held behind a hatched screen with the reason it may upset, a show key that lifts the screen, and a hide key to lay it back. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, OverlayVariant, Size, StackVariant, TextVariant, button, caption, overlay, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContentWarning`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContentWarningProps {
    /// Why it is held back.
    #[prop(default)]
    pub reason: Prop<SharedString>,
    /// The post behind the screen.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// A hatched or dim screen.
    #[prop(default)]
    pub variant: Prop<ContentWarningVariant>,
}

/// The looks of [`ContentWarning`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContentWarningVariant {
    /// A hatched screen.
    #[default]
    Hatch,
    /// A dim screen.
    Dim,
}

/// What a [`ContentWarning`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContentWarningEvent {
    /// The post was shown or hidden again.
    #[args(shown)]
    Reveal(bool),
}

/// a post held behind a hatched screen with the reason it may upset, a show key that lifts the screen, and a hide key to lay it back.
#[component]
pub fn ContentWarning(props: ContentWarningProps, cx: Scope<ContentWarningEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let hidden = signal(true);
            let back = dynamic(move || if hidden.get() { caption().text(copy::CW_HELD()).variant(CaptionVariant::Note).into_element() } else { button().label(copy::CW_HIDE()).variant(ButtonVariant::Quiet).size(Size::Small)
              .on_press(move || { hidden.set(true); cx.emit(ContentWarningEvent::Reveal(false)) }).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    overlay().open(hidden).message(copy::CW_TITLE()).detail(props.reason).dismiss(copy::CW_SHOW())
                        .variant(Prop::bind(move || match props.variant.get() { ContentWarningVariant::Hatch => OverlayVariant::Hatch, ContentWarningVariant::Dim => OverlayVariant::Dim }))
                        .on_dismiss(move || { hidden.set(false); cx.emit(ContentWarningEvent::Reveal(true)) })
                        .child(
                            text().text(props.text).variant(TextVariant::Body)
                        )
                )
                .child(
                    back
                )
        })
    })
}
