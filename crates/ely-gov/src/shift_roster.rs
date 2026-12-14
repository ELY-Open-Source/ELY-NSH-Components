//! 2501 ShiftRoster: the duty roster: who is on duty now, and the shifts across the week with each officer's post. (compose 13cd6e1b)

use ely_nsh_base::{AvatarGroupVariant, Size, StackVariant, WeekViewVariant, avatar_group, stack, week_view};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ShiftRoster`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ShiftRosterProps {
    /// The first day shown, `2026-12-07`.
    #[prop(default)]
    pub start: Prop<SharedString>,
    /// Each shift: day 0 to 6, from, to, officer and post.
    #[prop(default)]
    pub shifts: Prop<Vec<Vec<SharedString>>>,
    /// The officers on duty now.
    #[prop(default)]
    pub on_duty: Prop<Vec<SharedString>>,
    /// A week or a day.
    #[prop(default)]
    pub variant: Prop<ShiftRosterVariant>,
}

/// The looks of [`ShiftRoster`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ShiftRosterVariant {
    /// A week.
    #[default]
    Week,
    /// A day.
    Day,
}

/// What a [`ShiftRoster`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ShiftRosterEvent {
    /// A shift was chosen.
    #[args(shift)]
    Select(u32),
}

/// the duty roster: who is on duty now, and the shifts across the week with each officer's post.
#[component]
pub fn ShiftRoster(props: ShiftRosterProps, cx: Scope<ShiftRosterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    avatar_group().names(props.on_duty).label(copy::SH_NOW()).max(8).overflow(copy::SH_OVERFLOW()).more(copy::SH_MORE()).variant(AvatarGroupVariant::Row).size(Size::Small)
                )
                .child(
                    week_view().label(copy::SH_WEEK()).start(props.start).events(props.shifts).weekdays(split(copy::SH_WEEKDAYS())).now(copy::SH_NOW_LINE())
                        .variant(Prop::bind(move || match props.variant.get() { ShiftRosterVariant::Week => WeekViewVariant::Week, ShiftRosterVariant::Day => WeekViewVariant::Day }))
                        .on_select(move |i: &u32| cx.emit(ShiftRosterEvent::Select(*i)))
                )
        })
    })
}
