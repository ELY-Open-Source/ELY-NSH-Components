//! 2506 SafetyAnnouncement: a public safety announcement: the current notice as a card with its date and a read-more key, and earlier notices to open. (compose 13cd6e1b)

use ely_nsh_base::{CardVariant, Size, StackVariant, card, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SafetyAnnouncement`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SafetyAnnouncementProps {
    /// The notice.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its text.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// When it was issued.
    #[prop(default)]
    pub issued: Prop<SharedString>,
    /// Earlier notices.
    #[prop(default)]
    pub earlier: Prop<Vec<SharedString>>,
    /// When each earlier notice was issued.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// An outline or ink card.
    #[prop(default)]
    pub variant: Prop<SafetyAnnouncementVariant>,
}

/// The looks of [`SafetyAnnouncement`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SafetyAnnouncementVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`SafetyAnnouncement`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SafetyAnnouncementEvent {
    /// Read more was pressed.
    Read,
    /// An earlier notice was opened.
    #[args(notice)]
    Open(u32),
}

/// a public safety announcement: the current notice as a card with its date and a read-more key, and earlier notices to open.
#[component]
pub fn SafetyAnnouncement(props: SafetyAnnouncementProps, cx: Scope<SafetyAnnouncementEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    card().title(props.title).body(props.body).meta(props.issued).action(copy::SA_READ())
                        .variant(Prop::bind(move || match props.variant.get() { SafetyAnnouncementVariant::Outline => CardVariant::Outline, SafetyAnnouncementVariant::Ink => CardVariant::Ink }))
                        .on_action(move || cx.emit(SafetyAnnouncementEvent::Read))
                )
                .child(
                    list().label(copy::SA_EARLIER()).items(props.earlier).descriptions(props.dates).empty(copy::SA_NONE()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(SafetyAnnouncementEvent::Open(*i)))
                )
        })
    })
}
