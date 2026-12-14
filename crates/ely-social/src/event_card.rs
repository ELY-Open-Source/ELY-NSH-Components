//! 1909 EventCard: an event at a glance: its date stamped large, title, time and place, who is going, and keys to open it and reply. (compose 514165b9)

use ely_nsh_base::{AvatarGroupVariant, ButtonVariant, CardVariant, DescriptionListVariant, SegmentDisplayVariant, Size, StackVariant, avatar_group, button, card, description_list, segment_display, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EventCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EventCardProps {
    /// The event's name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its date, as stamped: month and day.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// When it runs.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// Where it is.
    #[prop(default)]
    pub place: Prop<SharedString>,
    /// Who is going.
    #[prop(default)]
    pub going: Prop<Vec<SharedString>>,
    /// An outline or ink card.
    #[prop(default)]
    pub variant: Prop<EventCardVariant>,
}

/// The looks of [`EventCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EventCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`EventCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EventCardEvent {
    /// The event was opened.
    Open,
    /// The reply key was pressed.
    Rsvp,
}

/// an event at a glance: its date stamped large, title, time and place, who is going, and keys to open it and reply.
#[component]
pub fn EventCard(props: EventCardProps, cx: Scope<EventCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.title).action(copy::EC_OPEN())
                .meta(Prop::bind(move || SharedString::from(copy::EC_GOING().replace("{n}", &props.going.with(|g| g.len()).to_string()))))
                .variant(Prop::bind(move || match props.variant.get() { EventCardVariant::Outline => CardVariant::Outline, EventCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(EventCardEvent::Open))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(copy::EC_DATE()).value(props.date).variant(SegmentDisplayVariant::Lcd)
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    description_list().terms(split(copy::EC_TERMS())).details(Prop::bind(move || vec![props.time.get(), props.place.get()])).variant(DescriptionListVariant::Rows)
                                )
                                .child(
                                    avatar_group().names(props.going).label(copy::EC_WHO()).max(4u32).overflow(copy::EC_OVERFLOW()).more(copy::EC_MORE()).variant(AvatarGroupVariant::Stack).size(Size::Small)
                                )
                        )
                        .child(
                            button().label(copy::EC_RSVP()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(EventCardEvent::Rsvp))
                        )
                )
        })
    })
}
