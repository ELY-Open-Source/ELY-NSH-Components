//! 1307 MixSnapshot: saved states of the mix: the list of snapshots with when each was saved, keys to recall or save, and an A/B key to compare with the current mix. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, TimelineVariant, ToggleButtonVariant, button, stack, timeline, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MixSnapshot`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MixSnapshotProps {
    /// The snapshot names.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// When each was saved.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The snapshot recalled last.
    #[prop(default)]
    pub current: Prop<u32>,
    /// Rail or ledger list.
    #[prop(default)]
    pub variant: Prop<MixSnapshotVariant>,
}

/// The looks of [`MixSnapshot`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MixSnapshotVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`MixSnapshot`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MixSnapshotEvent {
    /// A snapshot was recalled.
    #[args(snapshot)]
    Recall(u32),
    /// Save was pressed.
    Save,
    /// A/B compare was switched.
    #[args(on)]
    Compare(bool),
}

/// saved states of the mix: the list of snapshots with when each was saved, keys to recall or save, and an A/B key to compare with the current mix.
#[component]
pub fn MixSnapshot(props: MixSnapshotProps, cx: Scope<MixSnapshotEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.current.get_untracked());
            effect(move || at.set(props.current.get()));
            let details = move || props.names.with(|n| n.iter().map(|_| SharedString::default()).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    timeline().label(copy::SS_LIST()).events(props.names).times(props.times).details(Prop::bind(details)).now(copy::SS_NOW()).current(Prop::bind(move || at.get()))
                        .variant(Prop::bind(move || match props.variant.get() { MixSnapshotVariant::Rail => TimelineVariant::Rail, MixSnapshotVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| { at.set(*i); cx.emit(MixSnapshotEvent::Recall(*i)) })
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::SS_SAVE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(MixSnapshotEvent::Save))
                        )
                        .child(
                            toggle_button().label(copy::SS_COMPARE()).variant(ToggleButtonVariant::Accent).size(Size::Small).on_change(move |v: &bool| cx.emit(MixSnapshotEvent::Compare(*v)))
                        )
                )
        })
    })
}
