//! 1467 VersionStack: the versions of a cut, oldest first, with when each was uploaded and what changed, and a key to upload the next. (compose dd463052)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, TimelineVariant, button, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VersionStack`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VersionStackProps {
    /// The versions.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// When each was uploaded.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// What changed in each.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// The version on show.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A rail or ledger.
    #[prop(default)]
    pub variant: Prop<VersionStackVariant>,
}

/// The looks of [`VersionStack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VersionStackVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`VersionStack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VersionStackEvent {
    /// A version was opened.
    #[args(version)]
    Select(u32),
    /// Upload was pressed.
    Upload,
}

/// the versions of a cut, oldest first, with when each was uploaded and what changed, and a key to upload the next.
#[component]
pub fn VersionStack(props: VersionStackProps, cx: Scope<VersionStackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    timeline().label(copy::VE_LABEL()).events(props.versions).times(props.times).details(props.notes).now(copy::VE_NOW()).current(props.current)
                        .variant(Prop::bind(move || match props.variant.get() { VersionStackVariant::Rail => TimelineVariant::Rail, VersionStackVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(VersionStackEvent::Select(*i)))
                )
                .child(
                    button().label(copy::VE_UPLOAD()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(VersionStackEvent::Upload))
                )
        })
    })
}
