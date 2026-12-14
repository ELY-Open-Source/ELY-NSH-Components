//! 2046 FanLeaderboard: the top fans: each with their rank, avatar, name and points, the top three marked, and a span to rank over. (compose 91068e5b)

use ely_nsh_base::{AvatarVariant, BadgeVariant, ButtonVariant, CounterVariant, SegmentedControlVariant, Size, StackVariant, avatar, badge, button, counter, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FanLeaderboard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FanLeaderboardProps {
    /// The fans, highest first.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's points.
    #[prop(default)]
    pub points: Prop<Vec<u32>>,
    /// Square or round avatars.
    #[prop(default)]
    pub variant: Prop<FanLeaderboardVariant>,
}

/// The looks of [`FanLeaderboard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FanLeaderboardVariant {
    /// Square avatars.
    #[default]
    Square,
    /// Round avatars.
    Round,
}

/// What a [`FanLeaderboard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FanLeaderboardEvent {
    /// The span changed.
    #[args(span)]
    Span(u32),
    /// A fan was opened.
    #[args(fan)]
    Open(u32),
}

/// the top fans: each with their rank, avatar, name and points, the top three marked, and a span to rank over.
#[component]
pub fn FanLeaderboard(props: FanLeaderboardProps, cx: Scope<FanLeaderboardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let span = signal(0u32);
            let rows = dynamic(move || { let look = match props.variant.get() { FanLeaderboardVariant::Square => AvatarVariant::Square, FanLeaderboardVariant::Round => AvatarVariant::Round };
              stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().map(move |(i, n)|
                stack().variant(StackVariant::Row)
                  .child(counter().label(copy::FL_RANK()).value(i as u32 + 1).places(2u32).variant(if i < 3 { CounterVariant::Ink } else { CounterVariant::Cells }).size(Size::Small))
                  .child(avatar().name(n.clone()).variant(look).size(Size::Small))
                  .child(button().label(n).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(FanLeaderboardEvent::Open(i as u32))))
                  .child(badge().label(SharedString::from(copy::FL_POINTS().replace("{n}", &props.points.with(|p| p.get(i).copied().unwrap_or(0)).to_string()))).variant(BadgeVariant::Outline).size(Size::Small)))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::FL_SPAN()).items(split(copy::FL_SPANS())).value(Prop::bind(move || span.get())).variant(SegmentedControlVariant::Outline).size(Size::Small)
                        .on_change(move |i: &u32| { span.set(*i); cx.emit(FanLeaderboardEvent::Span(*i)) })
                )
                .child(
                    rows
                )
        })
    })
}
