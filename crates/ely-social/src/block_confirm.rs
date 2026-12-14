//! 1944 BlockConfirm: the question before blocking: what blocking does, a box to report them too, and cancel and block keys. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, DialogVariant, Size, StackVariant, TextVariant, button, checkbox, dialog, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BlockConfirm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BlockConfirmProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// Who would be blocked.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// An outline or destructive dialog.
    #[prop(default)]
    pub variant: Prop<BlockConfirmVariant>,
}

/// The looks of [`BlockConfirm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BlockConfirmVariant {
    /// A destructive dialog.
    #[default]
    Destructive,
    /// An outline dialog.
    Outline,
}

/// What a [`BlockConfirm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BlockConfirmEvent {
    /// They were blocked; true when reported too.
    #[args(report)]
    Block(bool),
    /// The question was dismissed.
    Cancel,
}

/// the question before blocking: what blocking does, a box to report them too, and cancel and block keys.
#[component]
pub fn BlockConfirm(props: BlockConfirmProps, cx: Scope<BlockConfirmEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let report = signal(false);
            dialog().open(props.open).size(Size::Small)
                .title(Prop::bind(move || SharedString::from(copy::BK_TITLE().replace("{name}", &props.name.get()))))
                .variant(Prop::bind(move || match props.variant.get() { BlockConfirmVariant::Destructive => DialogVariant::Destructive, BlockConfirmVariant::Outline => DialogVariant::Outline }))
                .on_close(move || cx.emit(BlockConfirmEvent::Cancel))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            text().text(copy::BK_BODY()).variant(TextVariant::Body)
                        )
                        .child(
                            checkbox().label(copy::BK_REPORT()).checked(report).on_change(move |v: &bool| report.set(*v))
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    button().label(copy::BK_CANCEL()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(BlockConfirmEvent::Cancel))
                                )
                                .child(
                                    button().label(copy::BK_BLOCK()).variant(ButtonVariant::Accent).on_press(move || cx.emit(BlockConfirmEvent::Block(report.get_untracked())))
                                )
                        )
                )
        })
    })
}
