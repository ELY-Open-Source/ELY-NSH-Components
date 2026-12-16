//! 2558 FileDiffApproval: a file change to approve: the file, its lines before and after split or unified with the lines added and removed, and keys to reject or approve. (compose 20975926)

use ely_nsh_base::{ButtonVariant, DiffViewerVariant, HeadingVariant, StackVariant, button, diff_viewer, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FileDiffApproval`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FileDiffApprovalProps {
    /// The file changed.
    #[prop(default)]
    pub file: Prop<SharedString>,
    /// The lines before.
    #[prop(default)]
    pub before: Prop<Vec<SharedString>>,
    /// The lines after.
    #[prop(default)]
    pub after: Prop<Vec<SharedString>>,
    /// Split or unified.
    #[prop(default)]
    pub variant: Prop<FileDiffApprovalVariant>,
}

/// The looks of [`FileDiffApproval`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FileDiffApprovalVariant {
    /// Split.
    #[default]
    Split,
    /// Unified.
    Unified,
}

/// What a [`FileDiffApproval`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FileDiffApprovalEvent {
    /// The change was approved.
    Approve,
    /// The change was rejected.
    Reject,
}

/// a file change to approve: the file, its lines before and after split or unified with the lines added and removed, and keys to reject or approve.
#[component]
pub fn FileDiffApproval(props: FileDiffApprovalProps, cx: Scope<FileDiffApprovalEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.file).index(copy::FD_PENDING()).variant(HeadingVariant::Section)
                )
                .child(
                    diff_viewer().label(copy::FD_TITLE()).titles(split(copy::FD_SIDES())).before(props.before).after(props.after).counts(split(copy::FD_COUNTS())).modes(split(copy::FD_MODES()))
                        .variant(Prop::bind(move || match props.variant.get() { FileDiffApprovalVariant::Split => DiffViewerVariant::Split, FileDiffApprovalVariant::Unified => DiffViewerVariant::Unified }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::FD_REJECT()).variant(ButtonVariant::Outline).on_press(move || cx.emit(FileDiffApprovalEvent::Reject))
                        )
                        .child(
                            button().label(copy::FD_APPROVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(FileDiffApprovalEvent::Approve))
                        )
                )
        })
    })
}
