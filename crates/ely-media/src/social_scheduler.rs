//! 2061 SocialScheduler: posts queued for the social accounts: a calendar of the month, the posts on the chosen day with their network and time, and a key to add one. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CalendarVariant, ListVariant, Size, StackVariant, button, calendar, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SocialScheduler`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SocialSchedulerProps {
    /// The chosen day, `2026-12-09`.
    #[prop(default)]
    pub day: Prop<SharedString>,
    /// The posts on that day.
    #[prop(default)]
    pub posts: Prop<Vec<SharedString>>,
    /// Each post's network.
    #[prop(default)]
    pub networks: Prop<Vec<SharedString>>,
    /// Each post's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A ruled or plain calendar.
    #[prop(default)]
    pub variant: Prop<SocialSchedulerVariant>,
}

/// The looks of [`SocialScheduler`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SocialSchedulerVariant {
    /// Ruled.
    #[default]
    Ruled,
    /// Plain.
    Plain,
}

/// What a [`SocialScheduler`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SocialSchedulerEvent {
    /// Another day was chosen.
    #[args(day)]
    Day(String),
    /// A post was opened.
    #[args(post)]
    Open(u32),
    /// A new post was asked for.
    Add,
}

/// posts queued for the social accounts: a calendar of the month, the posts on the chosen day with their network and time, and a key to add one.
#[component]
pub fn SocialScheduler(props: SocialSchedulerProps, cx: Scope<SocialSchedulerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    calendar().label(copy::SS_LABEL()).value(props.day).controls(split(copy::SS_CONTROLS())).weekdays(split(copy::SS_WEEKDAYS())).months(split(copy::SS_MONTHS()))
                        .variant(Prop::bind(move || match props.variant.get() { SocialSchedulerVariant::Ruled => CalendarVariant::Ruled, SocialSchedulerVariant::Plain => CalendarVariant::Plain }))
                        .on_change(move |d: &String| cx.emit(SocialSchedulerEvent::Day(d.clone())))
                )
                .child(
                    list().label(copy::SS_POSTS()).items(props.posts).empty(copy::SS_EMPTY()).variant(ListVariant::Rows).size(Size::Small)
                        .descriptions(Prop::bind(move || props.networks.with(|n| n.iter().enumerate().map(|(i, s)| SharedString::from(format!("{s} · {}", props.times.with(|t| t.get(i).cloned().unwrap_or_default())))).collect::<Vec<_>>())))
                        .on_select(move |i: &u32| cx.emit(SocialSchedulerEvent::Open(*i)))
                )
                .child(
                    button().label(copy::SS_ADD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(SocialSchedulerEvent::Add))
                )
        })
    })
}
