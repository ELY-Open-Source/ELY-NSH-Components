//! 2156 DailyRewards: a week of daily rewards: each day's reward, the days claimed checked, today's waiting to be claimed, and the streak so far. (compose d6285785)

use ely_nsh_base::{CaptionVariant, HeadingVariant, IconGlyph, KeyCapVariant, StackVariant, caption, heading, key_cap, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DailyRewards`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DailyRewardsProps {
    /// Each day's reward.
    #[prop(default)]
    pub rewards: Prop<Vec<SharedString>>,
    /// Days claimed.
    #[prop(default)]
    pub claimed: Prop<u32>,
    /// Today's day, from 0.
    #[prop(default)]
    pub today: Prop<u32>,
    /// Outline or solid days.
    #[prop(default)]
    pub variant: Prop<DailyRewardsVariant>,
}

/// The looks of [`DailyRewards`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DailyRewardsVariant {
    /// Outline days.
    #[default]
    Outline,
    /// Solid days.
    Solid,
}

/// What a [`DailyRewards`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DailyRewardsEvent {
    /// Today's reward was claimed.
    #[args(day)]
    Claim(u32),
}

/// a week of daily rewards: each day's reward, the days claimed checked, today's waiting to be claimed, and the streak so far.
#[component]
pub fn DailyRewards(props: DailyRewardsProps, cx: Scope<DailyRewardsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let days = dynamic(move || stack().variant(StackVariant::Grid).columns(7).children(props.rewards.get().into_iter().enumerate().map(move |(i, r)| { let k = i as u32;
              let done = k < props.claimed.get();
              let now = k == props.today.get() && !done;
              key_cap().label(SharedString::from(copy::DR_DAY().replace("{n}", &(i + 1).to_string()))).glyph(if done { Some(IconGlyph::Check) } else { None })
                .variant(match (now, props.variant.get()) { (true, _) => KeyCapVariant::Primary, (false, DailyRewardsVariant::Outline) => KeyCapVariant::Outline, (false, DailyRewardsVariant::Solid) => KeyCapVariant::Primary })
                .on_press(move || if now { cx.emit(DailyRewardsEvent::Claim(k)) })
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::DR_TITLE()).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::DR_STREAK().replace("{n}", &props.claimed.get().to_string()))))
                )
                .child(
                    days
                )
                .child(
                    caption().text(Prop::bind(move || props.rewards.with(|r| r.get(props.today.get() as usize).cloned().unwrap_or_default()))).variant(CaptionVariant::Figure)
                )
        })
    })
}
