//! 2515 CommunityCenter: booking a community centre room: the room to see, its bookings across the week, and a key to book. (compose 5fb7f096)

use ely_nsh_base::{ButtonVariant, PanelVariant, Size, WeekViewVariant, button, panel, segmented_control, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommunityCenter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommunityCenterProps {
    /// The rooms.
    #[prop(default)]
    pub rooms: Prop<Vec<SharedString>>,
    /// The room shown.
    #[prop(default)]
    pub room: Prop<u32>,
    /// The first day shown, `2026-12-07`.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// The room's bookings: day 0 to 6, from, to, title and host.
    #[prop(default)]
    pub bookings: Prop<Vec<Vec<SharedString>>>,
    /// A week or a day.
    #[prop(default)]
    pub variant: Prop<CommunityCenterVariant>,
}

/// The looks of [`CommunityCenter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommunityCenterVariant {
    /// A week.
    #[default]
    Week,
    /// A day.
    Day,
}

/// What a [`CommunityCenter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommunityCenterEvent {
    /// Another room was chosen.
    #[args(room)]
    Room(u32),
    /// Book was pressed.
    Book,
}

/// booking a community centre room: the room to see, its bookings across the week, and a key to book.
#[component]
pub fn CommunityCenter(props: CommunityCenterProps, cx: Scope<CommunityCenterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::CN_TITLE()).meta(Prop::bind(move || props.rooms.with(|r| r.get(props.room.get() as usize).cloned().unwrap_or_default()))).variant(PanelVariant::Ruled)
                .child(
                    segmented_control().label(copy::CN_ROOMS()).items(props.rooms).value(props.room).size(Size::Small).on_change(move |i: &u32| cx.emit(CommunityCenterEvent::Room(*i)))
                )
                .child(
                    week_view().label(copy::CN_WEEK()).start(props.start).events(props.bookings).weekdays(split(copy::CN_WEEKDAYS())).now(copy::CN_NOW())
                        .variant(Prop::bind(move || match props.variant.get() { CommunityCenterVariant::Week => WeekViewVariant::Week, CommunityCenterVariant::Day => WeekViewVariant::Day }))
                )
                .child(
                    button().label(copy::CN_BOOK()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CommunityCenterEvent::Book))
                )
        })
    })
}
