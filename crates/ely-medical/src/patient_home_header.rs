//! 0817 PatientHomeHeader: the top of a patient's home screen: a greeting by name, the next visit under it, their photo, unread messages on a lamp, and keys for messages and settings. (compose 7c58d73b)

use ely_nsh_base::{BadgeVariant, LargeTitleHeaderVariant, Size, StackVariant, avatar, badge, large_title_header, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PatientHomeHeader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PatientHomeHeaderProps {
    /// The patient's first name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Their photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// The next visit, one line.
    #[prop(default)]
    pub next: Prop<SharedString>,
    /// Unread messages.
    #[prop(default)]
    pub unread: Prop<u32>,
    /// Plain or ink head.
    #[prop(default)]
    pub variant: Prop<PatientHomeHeaderVariant>,
}

/// The looks of [`PatientHomeHeader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PatientHomeHeaderVariant {
    /// A plain head.
    #[default]
    Plain,
    /// An ink head.
    Ink,
}

/// What a [`PatientHomeHeader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PatientHomeHeaderEvent {
    /// The messages (0) or settings (1) key was pressed.
    #[args(key)]
    Action(u32),
}

/// the top of a patient's home screen: a greeting by name, the next visit under it, their photo, unread messages on a lamp, and keys for messages and settings.
#[component]
pub fn PatientHomeHeader(props: PatientHomeHeaderProps, cx: Scope<PatientHomeHeaderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let unread = move || SharedString::from(copy::PH_UNREAD().replace("{n}", &props.unread.get().to_string()));
            large_title_header().title(Prop::bind(move || SharedString::from(copy::PH_GREETING().replace("{name}", &props.name.get())))).subtitle(props.next).labels(split(copy::PH_KEYS()))
                .variant(Prop::bind(move || match props.variant.get() { PatientHomeHeaderVariant::Plain => LargeTitleHeaderVariant::Plain, PatientHomeHeaderVariant::Ink => LargeTitleHeaderVariant::Ink }))
                .on_action(move |i: &u32| cx.emit(PatientHomeHeaderEvent::Action(*i)))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).src(props.src).size(Size::Large)
                        )
                        .child(
                            badge().label(Prop::bind(unread)).announce(Prop::bind(unread)).variant(Prop::bind(move || if props.unread.get() > 0 { BadgeVariant::Live } else { BadgeVariant::Outline }))
                        )
                )
        })
    })
}
