//! 1490 StreamKeyField: the stream key: hidden until shown, a key to copy it, and a key to make a new one after a check. (compose dd463052)

use ely_nsh_base::{CopyButtonVariant, InlineConfirmVariant, PasswordFieldVariant, Size, StackVariant, copy_button, inline_confirm, password_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StreamKeyField`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StreamKeyFieldProps {
    /// The stream key.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Danger or plain reset.
    #[prop(default)]
    pub variant: Prop<StreamKeyFieldVariant>,
}

/// The looks of [`StreamKeyField`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StreamKeyFieldVariant {
    /// A danger reset.
    #[default]
    Danger,
    /// A plain reset.
    Plain,
}

/// What a [`StreamKeyField`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StreamKeyFieldEvent {
    /// A new key was asked for.
    Reset,
}

/// the stream key: hidden until shown, a key to copy it, and a key to make a new one after a check.
#[component]
pub fn StreamKeyField(props: StreamKeyFieldProps, cx: Scope<StreamKeyFieldEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    password_field().label(copy::KF_LABEL()).value(props.value).hint(copy::KF_HINT()).reveal(copy::KF_REVEAL()).variant(PasswordFieldVariant::Current).size(Size::Small)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            copy_button().value(props.value).label(copy::KF_COPY()).variant(CopyButtonVariant::Outline).size(Size::Small)
                        )
                        .child(
                            inline_confirm().action(copy::KF_RESET()).prompt(copy::KF_PROMPT()).confirm(copy::KF_CONFIRM()).cancel(copy::KF_CANCEL()).done(copy::KF_DONE()).size(Size::Small)
                                .variant(Prop::bind(move || match props.variant.get() { StreamKeyFieldVariant::Danger => InlineConfirmVariant::Danger, StreamKeyFieldVariant::Plain => InlineConfirmVariant::Plain }))
                                .on_confirm(move || cx.emit(StreamKeyFieldEvent::Reset))
                        )
                )
        })
    })
}
