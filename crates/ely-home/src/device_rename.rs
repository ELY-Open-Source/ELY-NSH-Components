//! 1607 DeviceRename: a device's name to edit in place, with a line on what makes a good name. (compose 7fde77d6)

use ely_nsh_base::{CaptionVariant, InlineEditVariant, StackVariant, caption, inline_edit, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DeviceRename`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DeviceRenameProps {
    /// The device's name.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Body or title type.
    #[prop(default)]
    pub variant: Prop<DeviceRenameVariant>,
}

/// The looks of [`DeviceRename`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DeviceRenameVariant {
    /// Body type.
    #[default]
    Body,
    /// Title type.
    Title,
}

/// What a [`DeviceRename`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DeviceRenameEvent {
    /// A new name was saved.
    #[args(name)]
    Commit(String),
}

/// a device's name to edit in place, with a line on what makes a good name.
#[component]
pub fn DeviceRename(props: DeviceRenameProps, cx: Scope<DeviceRenameEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    inline_edit().value(props.value).label(copy::RE_LABEL()).placeholder(copy::RE_PLACEHOLDER())
                        .variant(Prop::bind(move || match props.variant.get() { DeviceRenameVariant::Body => InlineEditVariant::Body, DeviceRenameVariant::Title => InlineEditVariant::Title }))
                        .on_commit(move |t: &String| cx.emit(DeviceRenameEvent::Commit(t.clone())))
                )
                .child(
                    caption().text(copy::RE_HINT()).variant(CaptionVariant::Note)
                )
        })
    })
}
