//! 0697 ReviewModeration: reviews waiting for a decision, the flagged ones first when asked, each with its author, stars and text and keys to publish or reject it. (compose bb3b4726)

use ely_nsh_base::{CardVariant, EmptyStateVariant, Size, StackVariant, button_group, card, empty_state, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReviewModeration`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReviewModerationProps {
    /// Each reviewer.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// Each review.
    #[prop(default)]
    pub texts: Prop<Vec<SharedString>>,
    /// Each review's stars.
    #[prop(default)]
    pub stars: Prop<Vec<u32>>,
    /// The reviews flagged by shoppers.
    #[prop(default)]
    pub flagged: Prop<Vec<u32>>,
    /// Outlined or railed cards.
    #[prop(default)]
    pub variant: Prop<ReviewModerationVariant>,
}

/// The looks of [`ReviewModeration`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReviewModerationVariant {
    /// Outlined cards.
    #[default]
    Outline,
    /// Railed cards.
    Rail,
}

/// What a [`ReviewModeration`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReviewModerationEvent {
    /// A review was published or rejected.
    #[args(index, publish)]
    Decide(u32, bool),
}

/// reviews waiting for a decision, the flagged ones first when asked, each with its author, stars and text and keys to publish or reject it.
#[component]
pub fn ReviewModeration(props: ReviewModerationProps, cx: Scope<ReviewModerationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let only = signal(false);
            let gone = signal(Vec::<u32>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let queue = dynamic(move || {
                let flagged = props.flagged.get();
                let left = props.authors.get().into_iter().enumerate().filter(|(i, _)| !gone.with(|g| g.contains(&(*i as u32))) && (!only.get() || flagged.contains(&(*i as u32)))).collect::<Vec<_>>();
                if left.is_empty() { return empty_state().title(copy::RM_DONE()).body(copy::RM_DONE_BODY()).variant(EmptyStateVariant::Inline).into_element(); }
                stack().variant(StackVariant::Column).children(left.into_iter().map(|(i, author)| {
                    card().title(author).meta(SharedString::from(copy::RM_STARS().replace("{n}", &props.stars.with(|s| s.get(i).copied().unwrap_or_default()).to_string())))
                        .body(props.texts.with(|t| t.get(i).cloned().unwrap_or_default()))
                        .variant(match props.variant.get() { ReviewModerationVariant::Outline => CardVariant::Outline, ReviewModerationVariant::Rail => CardVariant::Rail })
                        .child(button_group().label(copy::RM_DECIDE()).items(split(copy::RM_KEYS())).size(Size::Small)
                            .on_press(move |k: &u32| { gone.update(|g| g.push(i as u32)); cx.emit(ReviewModerationEvent::Decide(i as u32, *k == 0)) }))
                })).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    toggle_chip().label(copy::RM_FLAGGED()).pressed(Prop::bind(move || only.get())).on_change(move |v: &bool| only.set(*v))
                )
                .child(
                    queue
                )
        })
    })
}
