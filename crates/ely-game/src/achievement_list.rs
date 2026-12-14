//! 2124 AchievementList: achievements: a filter for all, earned and still to earn, each one with how far along it is and how rare it is among players. (compose d6285785)

use ely_nsh_base::{ProgressBarVariant, Size, StackVariant, label, progress_bar, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AchievementList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AchievementListProps {
    /// The achievements.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What each asks.
    #[prop(default)]
    pub goals: Prop<Vec<SharedString>>,
    /// How far along each is, 0 to 100.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// The share of players with each, 0 to 100.
    #[prop(default)]
    pub rarity: Prop<Vec<f64>>,
    /// Fill or cell bars.
    #[prop(default)]
    pub variant: Prop<AchievementListVariant>,
}

/// The looks of [`AchievementList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AchievementListVariant {
    /// Fill bars.
    #[default]
    Fill,
    /// Cell bars.
    Cells,
}

/// What a [`AchievementList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AchievementListEvent {
    /// The filter changed.
    #[args(filter)]
    Filter(u32),
}

/// achievements: a filter for all, earned and still to earn, each one with how far along it is and how rare it is among players.
#[component]
pub fn AchievementList(props: AchievementListProps, cx: Scope<AchievementListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let filter = signal(0u32);
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.names.get().into_iter().enumerate().filter_map(move |(i, n)| {
              let p = props.progress.with(|p| p.get(i).copied().unwrap_or(0.0));
              let earned = p >= 100.0;
              if (filter.get() == 1 && !earned) || (filter.get() == 2 && earned) { return None; }
              Some(stack().variant(StackVariant::Column)
                .child(label().text(n).note(props.goals.with(|g| g.get(i).cloned().unwrap_or_default())))
                .child(progress_bar().size(Size::Small).value(p)
                  .label(SharedString::from(copy::AL_RARE().replace("{n}", &format!("{:.1}", props.rarity.with(|r| r.get(i).copied().unwrap_or(0.0))))))
                  .format(if earned { copy::AL_EARNED() } else { copy::AL_PERCENT() })
                  .variant(match props.variant.get() { AchievementListVariant::Fill => ProgressBarVariant::Fill, AchievementListVariant::Cells => ProgressBarVariant::Cells }))
                .into_element())
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::AL_TITLE()).items(split(copy::AL_FILTERS())).value(Prop::bind(move || filter.get())).size(Size::Small)
                        .on_change(move |i: &u32| { filter.set(*i); cx.emit(AchievementListEvent::Filter(*i)) })
                )
                .child(
                    rows
                )
        })
    })
}
