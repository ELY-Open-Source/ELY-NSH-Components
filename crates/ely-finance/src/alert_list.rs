//! 0461 AlertList: price alerts as rows that swipe to pause, share or delete, a deleted one undoable for a moment. (compose b5d59089)

use ely_nsh_base::{SwipeActionsVariant, swipe_actions};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlertList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlertListProps {
    /// What each alert watches.
    #[prop(default)]
    pub alerts: Prop<Vec<SharedString>>,
    /// Each alert's state.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// Solid or plate actions.
    #[prop(default)]
    pub variant: Prop<AlertListVariant>,
}

/// The looks of [`AlertList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlertListVariant {
    /// Solid action plates.
    #[default]
    Solid,
    /// Outlined plates.
    Plates,
}

/// What a [`AlertList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertListEvent {
    /// An alert was paused.
    #[args(index)]
    Pause(u32),
    /// An alert was shared.
    #[args(index)]
    Share(u32),
    /// An alert was deleted.
    #[args(index)]
    Delete(u32),
    /// A deletion was undone.
    #[args(index)]
    Undo(u32),
}

/// price alerts as rows that swipe to pause, share or delete, a deleted one undoable for a moment.
#[component]
pub fn AlertList(props: AlertListProps, cx: Scope<AlertListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            swipe_actions().label(copy::AL_TITLE()).titles(props.alerts).details(props.states).labels(ely_nsh_base::copy::parts(copy::AL_LABELS()).into_iter().map(SharedString::from).collect::<Vec<_>>())
                .variant(Prop::bind(move || match props.variant.get() { AlertListVariant::Solid => SwipeActionsVariant::Solid, AlertListVariant::Plates => SwipeActionsVariant::Plates }))
                .on_pin(move |i: &u32| cx.emit(AlertListEvent::Pause(*i)))
                .on_export(move |i: &u32| cx.emit(AlertListEvent::Share(*i)))
                .on_delete(move |i: &u32| cx.emit(AlertListEvent::Delete(*i)))
                .on_undo(move |i: &u32| cx.emit(AlertListEvent::Undo(*i)))
        })
    })
}
