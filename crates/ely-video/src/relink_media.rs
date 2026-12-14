//! 1439 RelinkMedia: clips whose files went missing: each missing file to jump to, a folder to search, and a key to relink them all. (compose dd463052)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, ValidationSummaryVariant, button, stack, text_field, validation_summary};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RelinkMedia`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RelinkMediaProps {
    /// The missing files.
    #[prop(default)]
    pub missing: Prop<Vec<SharedString>>,
    /// The folder to search.
    #[prop(default)]
    pub folder: Prop<SharedString>,
    /// A box or banner.
    #[prop(default)]
    pub variant: Prop<RelinkMediaVariant>,
}

/// The looks of [`RelinkMedia`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RelinkMediaVariant {
    /// A box.
    #[default]
    Box,
    /// A banner.
    Banner,
}

/// What a [`RelinkMedia`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RelinkMediaEvent {
    /// A missing file was pressed.
    #[args(file)]
    Jump(u32),
    /// The folder changed.
    #[args(path)]
    Folder(String),
    /// Relink was pressed.
    Relink,
}

/// clips whose files went missing: each missing file to jump to, a folder to search, and a key to relink them all.
#[component]
pub fn RelinkMedia(props: RelinkMediaProps, cx: Scope<RelinkMediaEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    validation_summary().heading(copy::RM_HEADING()).items(props.missing).fields(props.missing).label(copy::RM_LABEL()).jump(copy::RM_JUMP())
                        .variant(Prop::bind(move || match props.variant.get() { RelinkMediaVariant::Box => ValidationSummaryVariant::Box, RelinkMediaVariant::Banner => ValidationSummaryVariant::Banner }))
                        .on_jump(move |i: &u32| cx.emit(RelinkMediaEvent::Jump(*i)))
                )
                .child(
                    text_field().label(copy::RM_FOLDER()).value(props.folder).placeholder(copy::RM_PLACEHOLDER()).size(Size::Small).on_submit(move |t: &String| cx.emit(RelinkMediaEvent::Folder(t.clone())))
                )
                .child(
                    button().label(copy::RM_RELINK()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(RelinkMediaEvent::Relink))
                )
        })
    })
}
