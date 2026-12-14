//! 2069 VersionHistory: the saved versions of a story: who saved each and when, two versions compared line by line, and a key to restore the older. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, DiffViewerVariant, ListVariant, Size, StackVariant, button, diff_viewer, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VersionHistory`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VersionHistoryProps {
    /// The versions, newest first.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// Who saved each.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The older version's lines.
    #[prop(default)]
    pub before: Prop<Vec<SharedString>>,
    /// The newer version's lines.
    #[prop(default)]
    pub after: Prop<Vec<SharedString>>,
    /// Split or unified.
    #[prop(default)]
    pub variant: Prop<VersionHistoryVariant>,
}

/// The looks of [`VersionHistory`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VersionHistoryVariant {
    /// Split.
    #[default]
    Split,
    /// Unified.
    Unified,
}

/// What a [`VersionHistory`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VersionHistoryEvent {
    /// A version was chosen.
    #[args(version)]
    Pick(u32),
    /// A version was restored.
    #[args(version)]
    Restore(u32),
}

/// the saved versions of a story: who saved each and when, two versions compared line by line, and a key to restore the older.
#[component]
pub fn VersionHistory(props: VersionHistoryProps, cx: Scope<VersionHistoryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let picked = signal(1u32);
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::VH_LABEL()).items(props.versions).descriptions(props.authors).empty(copy::VH_EMPTY()).variant(ListVariant::Index).size(Size::Small)
                        .on_select(move |i: &u32| { picked.set(*i); cx.emit(VersionHistoryEvent::Pick(*i)) })
                )
                .child(
                    diff_viewer().label(copy::VH_DIFF()).titles(split(copy::VH_SIDES())).before(props.before).after(props.after).counts(split(copy::VH_COUNTS())).modes(split(copy::VH_MODES()))
                        .variant(Prop::bind(move || match props.variant.get() { VersionHistoryVariant::Split => DiffViewerVariant::Split, VersionHistoryVariant::Unified => DiffViewerVariant::Unified }))
                )
                .child(
                    button().label(copy::VH_RESTORE()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(VersionHistoryEvent::Restore(picked.get_untracked())))
                )
        })
    })
}
