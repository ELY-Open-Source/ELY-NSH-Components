//! 1557 DoorAccessLog: who came and went through a door: each entry with how they got in and when, filtered by kind, with earlier entries on request. (compose 7fde77d6)

use ely_nsh_base::{ActivityLogVariant, HeadingVariant, StackVariant, activity_log, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DoorAccessLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DoorAccessLogProps {
    /// The door.
    #[prop(default)]
    pub door: Prop<SharedString>,
    /// Who each entry was.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// What each did.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// Each entry's kind: code, key or app.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// When.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A ledger or lines.
    #[prop(default)]
    pub variant: Prop<DoorAccessLogVariant>,
}

/// The looks of [`DoorAccessLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DoorAccessLogVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// Lines.
    Lines,
}

/// What a [`DoorAccessLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DoorAccessLogEvent {
    /// The kind shown changed: 0 all.
    #[args(kind)]
    Filter(u32),
    /// Earlier entries were asked for.
    Earlier,
}

/// who came and went through a door: each entry with how they got in and when, filtered by kind, with earlier entries on request.
#[component]
pub fn DoorAccessLog(props: DoorAccessLogProps, cx: Scope<DoorAccessLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.door).variant(HeadingVariant::Section)
                )
                .child(
                    activity_log().label(copy::DL_LABEL()).actors(props.people).actions(props.actions).kinds(props.kinds).times(props.times).labels(split(copy::DL_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { DoorAccessLogVariant::Ledger => ActivityLogVariant::Ledger, DoorAccessLogVariant::Lines => ActivityLogVariant::Lines }))
                        .on_filter(move |i: &u32| cx.emit(DoorAccessLogEvent::Filter(*i)))
                        .on_earlier(move || cx.emit(DoorAccessLogEvent::Earlier))
                )
        })
    })
}
