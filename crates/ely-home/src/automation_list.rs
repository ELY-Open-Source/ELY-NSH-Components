//! 1577 AutomationList: the home's automations, each with what starts it; swipe a row to pin, share or delete it. (compose 7fde77d6)

use ely_nsh_base::{HeadingVariant, StackVariant, SwipeActionsVariant, heading, stack, swipe_actions};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AutomationList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AutomationListProps {
    /// The automations.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What starts each.
    #[prop(default)]
    pub triggers: Prop<Vec<SharedString>>,
    /// Solid or plate actions.
    #[prop(default)]
    pub variant: Prop<AutomationListVariant>,
}

/// The looks of [`AutomationList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AutomationListVariant {
    /// Solid actions.
    #[default]
    Solid,
    /// Plate actions.
    Plates,
}

/// What a [`AutomationList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AutomationListEvent {
    /// An automation was pinned or unpinned.
    #[args(index)]
    Pin(u32),
    /// An automation was shared.
    #[args(index)]
    Share(u32),
    /// An automation was deleted.
    #[args(index)]
    Delete(u32),
}

/// the home's automations, each with what starts it; swipe a row to pin, share or delete it.
#[component]
pub fn AutomationList(props: AutomationListProps, cx: Scope<AutomationListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::AL_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    swipe_actions().label(copy::AL_TITLE()).titles(props.names).details(props.triggers).labels(split(copy::AL_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { AutomationListVariant::Solid => SwipeActionsVariant::Solid, AutomationListVariant::Plates => SwipeActionsVariant::Plates }))
                        .on_pin(move |i: &u32| cx.emit(AutomationListEvent::Pin(*i)))
                        .on_export(move |i: &u32| cx.emit(AutomationListEvent::Share(*i)))
                        .on_delete(move |i: &u32| cx.emit(AutomationListEvent::Delete(*i)))
                )
        })
    })
}
