//! 1865 PollPost: a poll: the question, the choices until a vote is cast, then each choice's share on a bar, the vote count and when it closes. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, HeadingVariant, ProgressBarVariant, RadioGroupVariant, StackVariant, caption, heading, progress_bar, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PollPost`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PollPostProps {
    /// The question.
    #[prop(default)]
    pub question: Prop<SharedString>,
    /// The choices.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The votes for each choice.
    #[prop(default)]
    pub votes: Prop<Vec<u32>>,
    /// When it closes.
    #[prop(default)]
    pub ends: Prop<SharedString>,
    /// Filled or celled bars.
    #[prop(default)]
    pub variant: Prop<PollPostVariant>,
}

/// The looks of [`PollPost`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PollPostVariant {
    /// Filled bars.
    #[default]
    Fill,
    /// Celled bars.
    Cells,
}

/// What a [`PollPost`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PollPostEvent {
    /// A vote was cast.
    #[args(option)]
    Vote(u32),
}

/// a poll: the question, the choices until a vote is cast, then each choice's share on a bar, the vote count and when it closes.
#[component]
pub fn PollPost(props: PollPostProps, cx: Scope<PollPostEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let voted = signal(None::<u32>);
            let total = move || props.votes.with(|v| v.iter().sum::<u32>() + voted.get().map_or(0, |_| 1));
            let results = dynamic(move || match voted.get() {
              None => radio_group().label(copy::PP_CHOOSE()).items(props.options.get()).value(u32::MAX).variant(RadioGroupVariant::Card)
                .on_change(move |i: &u32| { voted.set(Some(*i)); cx.emit(PollPostEvent::Vote(*i)) }).into_element(),
              Some(mine) => stack().variant(StackVariant::Column).children(props.options.get().into_iter().enumerate().map(move |(i, o)| {
                let n = props.votes.with(|v| v.get(i).copied().unwrap_or(0)) + u32::from(i as u32 == mine);
                progress_bar().label(if i as u32 == mine { SharedString::from(copy::PP_MINE().replace("{option}", &o)) } else { o }).value(n as f64 / total().max(1) as f64).format(copy::PP_SHARE())
                  .variant(match props.variant.get() { PollPostVariant::Fill => ProgressBarVariant::Fill, PollPostVariant::Cells => ProgressBarVariant::Cells }) })).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.question).variant(HeadingVariant::Section)
                )
                .child(
                    results
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::PP_TOTAL().replace("{n}", &total().to_string()).replace("{ends}", &props.ends.get()))))
                )
        })
    })
}
