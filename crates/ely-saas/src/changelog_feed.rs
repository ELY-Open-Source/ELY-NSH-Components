//! 1141 ChangelogFeed: what changed in the product, newest first: posts filtered by kind, each tagged new, improved or fixed with its date, a key for older ones and a key to subscribe. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, FeedVariant, Size, StackVariant, button, feed, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChangelogFeed`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChangelogFeedProps {
    /// The changes, newest first.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// When each shipped.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Each change's kind: 0 new, 1 improved, 2 fixed.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// A stream or cards.
    #[prop(default)]
    pub variant: Prop<ChangelogFeedVariant>,
}

/// The looks of [`ChangelogFeed`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChangelogFeedVariant {
    /// A stream.
    #[default]
    Stream,
    /// Cards.
    Cards,
}

/// What a [`ChangelogFeed`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChangelogFeedEvent {
    /// Older changes were asked for.
    More,
    /// Subscribing was asked for.
    Subscribe,
}

/// what changed in the product, newest first: posts filtered by kind, each tagged new, improved or fixed with its date, a key for older ones and a key to subscribe.
#[component]
pub fn ChangelogFeed(props: ChangelogFeedProps, cx: Scope<ChangelogFeedEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.kinds.with(|k| k.iter().enumerate().filter(|(_, x)| kind.get() == 0 || **x + 1 == kind.get()).map(|(i, _)| i).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segmented_control().label(copy::CL_FILTER()).items(split(copy::CL_KINDS())).value(Prop::bind(move || kind.get())).size(Size::Small).on_change(move |i: &u32| kind.set(*i))
                        )
                        .child(
                            button().label(copy::CL_SUBSCRIBE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ChangelogFeedEvent::Subscribe))
                        )
                )
                .child(
                    feed().label(copy::CL_LABEL()).more(copy::CL_MORE()).fresh(copy::CL_FRESH())
                        .authors(Prop::bind(move || props.kinds.with(|k| keep().into_iter().map(|i| SharedString::from(ely_nsh_base::copy::parts(copy::CL_KINDS()).into_iter().nth(k[i] as usize + 1).unwrap_or_default())).collect::<Vec<_>>())))
                        .posts(Prop::bind(move || props.titles.with(|t| keep().into_iter().map(|i| t.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .times(Prop::bind(move || props.dates.with(|d| keep().into_iter().map(|i| d.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ChangelogFeedVariant::Stream => FeedVariant::Stream, ChangelogFeedVariant::Cards => FeedVariant::Cards }))
                        .on_more(move || cx.emit(ChangelogFeedEvent::More))
                )
        })
    })
}
