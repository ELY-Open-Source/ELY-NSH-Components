//! 2263 AlarmAcknowledge: acknowledging alarms: how many wait, each alarm with when it came in to tick, a comment, and a key held to acknowledge the ticked ones. (compose 247baaca)

use ely_nsh_base::{CheckboxGroupVariant, HeadingVariant, HoldButtonVariant, StackVariant, checkbox_group, heading, hold_button, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlarmAcknowledge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlarmAcknowledgeProps {
    /// Each unacknowledged alarm.
    #[prop(default)]
    pub alarms: Prop<Vec<SharedString>>,
    /// When each came in.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<AlarmAcknowledgeVariant>,
}

/// The looks of [`AlarmAcknowledge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlarmAcknowledgeVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`AlarmAcknowledge`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlarmAcknowledgeEvent {
    /// The ticked alarms were acknowledged.
    #[args(alarms, comment)]
    Acknowledge(Vec<String>, String),
}

/// acknowledging alarms: how many wait, each alarm with when it came in to tick, a comment, and a key held to acknowledge the ticked ones.
#[component]
pub fn AlarmAcknowledge(props: AlarmAcknowledgeProps, cx: Scope<AlarmAcknowledgeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<String>::new());
            let note = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::AK_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::AK_WAITING().replace("{n}", &props.alarms.with(|a| a.len()).to_string()))))
                )
                .child(
                    checkbox_group().label(copy::AK_ALARMS()).items(props.alarms).hints(props.times).value(Prop::bind(move || picked.get().into_iter().map(SharedString::from).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { AlarmAcknowledgeVariant::List => CheckboxGroupVariant::List, AlarmAcknowledgeVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    text_field().label(copy::AK_COMMENT()).placeholder(copy::AK_COMMENT_HINT()).value(Prop::bind(move || SharedString::from(note.get()))).on_change(move |v: &String| note.set(v.clone()))
                )
                .child(
                    hold_button().label(copy::AK_HOLD()).variant(HoldButtonVariant::Confirm).disabled(Prop::bind(move || picked.with(|p| p.is_empty()))).on_confirm(move || cx.emit(AlarmAcknowledgeEvent::Acknowledge(picked.get_untracked(), note.get_untracked())))
                )
        })
    })
}
