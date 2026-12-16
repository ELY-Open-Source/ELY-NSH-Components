//! 2450 PublicSentiment: public sentiment on city matters: the mood over the last days, today's share of each mood, and the latest posts. (compose 5fb7f096)

use ely_nsh_base::{FeedVariant, LineChartVariant, PieChartVariant, StackVariant, feed, line_chart, pie_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PublicSentiment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PublicSentimentProps {
    /// Positive, neutral and negative posts per day.
    #[prop(default)]
    pub moods: Prop<Vec<Vec<f64>>>,
    /// The days.
    #[prop(default)]
    pub days: Prop<Vec<SharedString>>,
    /// Each post's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The latest posts, newest first.
    #[prop(default)]
    pub posts: Prop<Vec<SharedString>>,
    /// Each post's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<PublicSentimentVariant>,
}

/// The looks of [`PublicSentiment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PublicSentimentVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`PublicSentiment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PublicSentimentEvent {
    /// Older posts were asked for.
    More,
}

/// public sentiment on city matters: the mood over the last days, today's share of each mood, and the latest posts.
#[component]
pub fn PublicSentiment(props: PublicSentimentProps, cx: Scope<PublicSentimentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let today = move || props.moods.with(|m| m.iter().map(|s| s.last().copied().unwrap_or(0.0)).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            line_chart().label(copy::PT_TREND()).series(split(copy::PT_MOODS())).values(props.moods).ticks(props.days).unit(copy::PT_UNIT())
                                .variant(Prop::bind(move || match props.variant.get() { PublicSentimentVariant::Line => LineChartVariant::Line, PublicSentimentVariant::Area => LineChartVariant::Area }))
                        )
                        .child(
                            pie_chart().label(copy::PT_TODAY()).slices(split(copy::PT_MOODS())).values(Prop::bind(today)).unit(copy::PT_UNIT()).total(copy::PT_TOTAL()).variant(PieChartVariant::Donut)
                        )
                )
                .child(
                    feed().label(copy::PT_POSTS()).authors(props.authors).posts(props.posts).times(props.times).more(copy::PT_MORE()).variant(FeedVariant::Stream)
                        .on_more(move || cx.emit(PublicSentimentEvent::More))
                )
        })
    })
}
