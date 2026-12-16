//! 0522 CardRewardsPanel: reward points in a segment window, the bar to the next tier, the ways to spend them listed and one redeemed with a key. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, ListVariant, PanelVariant, ProgressBarVariant, SegmentDisplayVariant, button, list, panel, progress_bar, segment_display};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CardRewardsPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CardRewardsPanelProps {
    /// The points held.
    #[prop(default)]
    pub points: Prop<u32>,
    /// The points the next tier needs.
    #[prop(default)]
    pub next: Prop<u32>,
    /// The rewards.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// Each reward's cost in points, as the caller writes it.
    #[prop(default)]
    pub costs: Prop<Vec<SharedString>>,
    /// LED or LCD window.
    #[prop(default)]
    pub variant: Prop<CardRewardsPanelVariant>,
}

/// The looks of [`CardRewardsPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CardRewardsPanelVariant {
    /// An LED window.
    #[default]
    Led,
    /// An LCD window.
    Lcd,
}

/// What a [`CardRewardsPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardRewardsPanelEvent {
    /// A reward was redeemed.
    #[args(index)]
    Redeem(u32),
}

/// reward points in a segment window, the bar to the next tier, the ways to spend them listed and one redeemed with a key.
#[component]
pub fn CardRewardsPanel(props: CardRewardsPanelProps, cx: Scope<CardRewardsPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(0u32);
            panel().title(copy::RW_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    segment_display().label(copy::RW_POINTS()).unit(copy::RW_UNIT()).places(7).value(Prop::bind(move || SharedString::from(props.points.get().to_string())))
                        .variant(Prop::bind(move || match props.variant.get() { CardRewardsPanelVariant::Led => SegmentDisplayVariant::Led, CardRewardsPanelVariant::Lcd => SegmentDisplayVariant::Lcd }))
                )
                .child(
                    progress_bar().label(copy::RW_TIER()).format(copy::RW_TIER_VALUE()).variant(ProgressBarVariant::Cells)
                        .value(Prop::bind(move || if props.next.get() > 0 { (props.points.get() as f64 / props.next.get() as f64 * 100.0).min(100.0) } else { 100.0 }))
                )
                .child(
                    list().label(copy::RW_OPTIONS()).items(props.options).descriptions(props.costs).empty(copy::RW_EMPTY()).variant(ListVariant::Index)
                        .on_select(move |i: &u32| picked.set(*i))
                )
                .child(
                    button().label(copy::RW_REDEEM()).variant(ButtonVariant::Primary).on_press(move || cx.emit(CardRewardsPanelEvent::Redeem(picked.get())))
                )
        })
    })
}
