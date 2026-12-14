//! 0600 ReviewList: reviews as cards, each with its author, date, text and stars on a lamp bar, sorted newest, highest or lowest on a strip, more loaded at the foot. (compose bb3b4726)

use ely_nsh_base::{ButtonVariant, CardVariant, Size, StackVariant, button, card, led_bar, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReviewList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReviewListProps {
    /// Each reviewer.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// Each review.
    #[prop(default)]
    pub texts: Prop<Vec<SharedString>>,
    /// Each review's stars.
    #[prop(default)]
    pub stars: Prop<Vec<u32>>,
    /// When each was written.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Outlined or railed cards.
    #[prop(default)]
    pub variant: Prop<ReviewListVariant>,
}

/// The looks of [`ReviewList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReviewListVariant {
    /// Outlined review cards.
    #[default]
    Outline,
    /// Railed review cards.
    Rail,
}

/// What a [`ReviewList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReviewListEvent {
    /// The order was changed.
    #[args(order)]
    Sort(u32),
    /// More reviews were asked for.
    More,
}

/// reviews as cards, each with its author, date, text and stars on a lamp bar, sorted newest, highest or lowest on a strip, more loaded at the foot.
#[component]
pub fn ReviewList(props: ReviewListProps, cx: Scope<ReviewListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let order = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let sorted = move || {
                let mut idx: Vec<usize> = (0..props.authors.with(|a| a.len())).collect();
                let stars = props.stars.get();
                let at = |i: usize| stars.get(i).copied().unwrap_or_default();
                match order.get() { 1 => idx.sort_by_key(|&i| std::cmp::Reverse(at(i))), 2 => idx.sort_by_key(|&i| at(i)), _ => {} }
                idx
            };
            let cards = dynamic(move || stack().variant(StackVariant::Column).children(sorted().into_iter().map(|i| {
                let n = props.stars.with(|s| s.get(i).copied().unwrap_or_default());
                card().title(props.authors.with(|a| a.get(i).cloned().unwrap_or_default())).meta(props.dates.with(|d| d.get(i).cloned().unwrap_or_default()))
                    .body(props.texts.with(|t| t.get(i).cloned().unwrap_or_default()))
                    .variant(match props.variant.get() { ReviewListVariant::Outline => CardVariant::Outline, ReviewListVariant::Rail => CardVariant::Rail })
                    .child(led_bar().label(SharedString::from(copy::RL_STARS().replace("{n}", &n.to_string()))).value(n as f32 / 5.0).readout(SharedString::from(n.to_string())).segments(5).size(Size::Small))
            })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::RL_SORT()).items(split(copy::RL_SORTS())).value(Prop::bind(move || order.get())).size(Size::Small)
                        .on_change(move |i: &u32| { order.set(*i); cx.emit(ReviewListEvent::Sort(*i)) })
                )
                .child(
                    cards
                )
                .child(
                    button().label(copy::RL_MORE()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ReviewListEvent::More))
                )
        })
    })
}
