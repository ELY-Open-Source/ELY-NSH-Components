//! 0953 LivePoll: a question put to the class: the choices to vote on, a vote key, then the running tally as bars with the turnout; the vote can be changed until the poll closes. (compose 0ca0a536)

use ely_nsh_base::{BarChartVariant, ButtonVariant, CaptionVariant, HeadingVariant, RadioGroupVariant, StackVariant, bar_chart, button, caption, heading, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LivePoll`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LivePollProps {
    /// The question.
    #[prop(default)]
    pub question: Prop<SharedString>,
    /// The choices.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// Votes for each choice so far.
    #[prop(default)]
    pub votes: Prop<Vec<f64>>,
    /// The poll is over: no more voting.
    #[prop(default)]
    pub done: Prop<bool>,
    /// Choice list or cards.
    #[prop(default)]
    pub variant: Prop<LivePollVariant>,
}

/// The looks of [`LivePoll`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LivePollVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`LivePoll`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LivePollEvent {
    /// A vote was cast.
    #[args(choice)]
    Vote(u32),
}

/// a question put to the class: the choices to vote on, a vote key, then the running tally as bars with the turnout; the vote can be changed until the poll closes.
#[component]
pub fn LivePoll(props: LivePollProps, cx: Scope<LivePollEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let choice = signal(None::<u32>);
            let mine = signal(None::<u32>);
            let tally = move || props.votes.with(|v| { let mut t = v.clone(); if let Some(i) = mine.get() { if let Some(x) = t.get_mut(i as usize) { *x += 1.0 } } t });
            let turnout = move || SharedString::from(copy::LV_TURNOUT().replace("{n}", &(tally().iter().sum::<f64>() as u64).to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.question).variant(HeadingVariant::Title)
                )
                .child(
                    radio_group().label(copy::LV_CHOICES()).items(props.options).value(Prop::bind(move || choice.get().unwrap_or(u32::MAX))).disabled(props.done)
                        .variant(Prop::bind(move || match props.variant.get() { LivePollVariant::List => RadioGroupVariant::List, LivePollVariant::Card => RadioGroupVariant::Card }))
                        .on_change(move |i: &u32| choice.set(Some(*i)))
                )
                .child(
                    button().label(Prop::bind(move || SharedString::from(if mine.get().is_some() { copy::LV_CHANGE() } else { copy::LV_VOTE() })))
                        .variant(ButtonVariant::Primary).disabled(Prop::bind(move || props.done.get() || choice.get().is_none() || choice.get() == mine.get()))
                        .on_press(move || { if let Some(i) = choice.get() { mine.set(Some(i)); cx.emit(LivePollEvent::Vote(i)) } })
                )
                .child(
                    bar_chart().label(copy::LV_RESULTS()).series(vec![SharedString::from(copy::LV_SERIES())]).categories(props.options).values(Prop::bind(move || vec![tally()])).unit(copy::LV_UNIT()).variant(BarChartVariant::Grouped)
                )
                .child(
                    caption().text(Prop::bind(turnout)).index(copy::LV_LIVE()).variant(CaptionVariant::Note)
                )
        })
    })
}
