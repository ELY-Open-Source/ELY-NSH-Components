//! 2534 AttachmentChips: the files attached to a prompt: a chip for each with its size, how much of the upload limit they fill, and the total. (compose 20975926)

use ely_nsh_base::{AttachmentBarVariant, ProgressBarVariant, Size, StackVariant, attachment_bar, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AttachmentChips`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AttachmentChipsProps {
    /// Each file's name.
    #[prop(default)]
    pub files: Prop<Vec<SharedString>>,
    /// Each file's size in bytes.
    #[prop(default)]
    pub sizes: Prop<Vec<f64>>,
    /// The upload limit in bytes.
    #[prop(default)]
    pub limit: Prop<f64>,
    /// Chips shown before the rest fold.
    #[prop(default)]
    pub max: Prop<u32>,
    /// Chips or a rail.
    #[prop(default)]
    pub variant: Prop<AttachmentChipsVariant>,
}

/// The looks of [`AttachmentChips`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AttachmentChipsVariant {
    /// Chips.
    #[default]
    Chips,
    /// A rail.
    Rail,
}

/// What a [`AttachmentChips`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AttachmentChipsEvent {
    /// Attach was pressed.
    Add,
    /// A file was opened.
    #[args(file)]
    Open(u32),
    /// A file was removed.
    #[args(file)]
    Remove(u32),
}

/// the files attached to a prompt: a chip for each with its size, how much of the upload limit they fill, and the total.
#[component]
pub fn AttachmentChips(props: AttachmentChipsProps, cx: Scope<AttachmentChipsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let total = move || props.sizes.with(|s| s.iter().sum::<f64>());
            stack().variant(StackVariant::Column)
                .child(
                    attachment_bar().label(copy::AT_LABEL()).files(props.files).sizes(props.sizes).max(props.max).labels(ely_nsh_base::copy::parts_n(copy::AT_WORDS(), 5).into_iter().map(SharedString::from).collect::<Vec<_>>())
                        .variant(Prop::bind(move || match props.variant.get() { AttachmentChipsVariant::Chips => AttachmentBarVariant::Chips, AttachmentChipsVariant::Rail => AttachmentBarVariant::Rail }))
                        .on_add(move || cx.emit(AttachmentChipsEvent::Add))
                        .on_open(move |i: &u32| cx.emit(AttachmentChipsEvent::Open(*i)))
                        .on_remove(move |i: &u32| cx.emit(AttachmentChipsEvent::Remove(*i)))
                )
                .child(
                    progress_bar().label(copy::AT_LIMIT()).format(copy::AT_PERCENT()).variant(ProgressBarVariant::Cells).size(Size::Small)
                        .value(Prop::bind(move || { let l = props.limit.get(); if l <= 0.0 { 0.0 } else { (total() / l * 100.0).clamp(0.0, 100.0) } }))
                )
        })
    })
}
