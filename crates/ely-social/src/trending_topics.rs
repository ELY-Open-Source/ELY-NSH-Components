//! 1876 TrendingTopics: what is talked about now: a ranked list of topics, each with its category and post count, and a key for more. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, ListVariant, PanelVariant, StackVariant, button, list, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrendingTopics`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrendingTopicsProps {
    /// The topics, top first.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// Each topic's category.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// Each topic's post count, as shown.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// Ranked or plain rows.
    #[prop(default)]
    pub variant: Prop<TrendingTopicsVariant>,
}

/// The looks of [`TrendingTopics`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrendingTopicsVariant {
    /// Ranked rows.
    #[default]
    Index,
    /// Plain rows.
    Rows,
}

/// What a [`TrendingTopics`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrendingTopicsEvent {
    /// A topic was opened.
    #[args(topic)]
    Select(u32),
    /// More topics were asked for.
    More,
}

/// what is talked about now: a ranked list of topics, each with its category and post count, and a key for more.
#[component]
pub fn TrendingTopics(props: TrendingTopicsProps, cx: Scope<TrendingTopicsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::TT_TITLE()).meta(copy::TT_WHERE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            list().label(copy::TT_LABEL()).items(props.topics).empty(copy::TT_EMPTY())
                                .descriptions(Prop::bind(move || props.categories.with(|c| c.iter().zip(props.counts.get()).map(|(c, n)| SharedString::from(copy::TT_LINE().replace("{category}", c).replace("{n}", &n))).collect::<Vec<_>>())))
                                .variant(Prop::bind(move || match props.variant.get() { TrendingTopicsVariant::Index => ListVariant::Index, TrendingTopicsVariant::Rows => ListVariant::Rows }))
                                .on_select(move |i: &u32| cx.emit(TrendingTopicsEvent::Select(*i)))
                        )
                        .child(
                            button().label(copy::TT_MORE()).variant(ButtonVariant::Link).on_press(move || cx.emit(TrendingTopicsEvent::More))
                        )
                )
        })
    })
}
