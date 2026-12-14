//! 2157 BattlePassTrack: the pass's reward track: each level with its free reward above and premium reward below, the level reached, and keys to claim what is unlocked. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CardVariant, Size, StackVariant, StepIndicatorVariant, button, card, scroll_area, stack, step_indicator};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BattlePassTrack`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BattlePassTrackProps {
    /// Each level's free reward.
    #[prop(default)]
    pub free: Prop<Vec<SharedString>>,
    /// Each level's premium reward.
    #[prop(default)]
    pub paid: Prop<Vec<SharedString>>,
    /// The level reached.
    #[prop(default)]
    pub level: Prop<u32>,
    /// Levels already claimed.
    #[prop(default)]
    pub claimed: Prop<Vec<u32>>,
    /// Whether the premium pass is owned.
    #[prop(default)]
    pub premium: Prop<bool>,
    /// Ink or outline cards.
    #[prop(default)]
    pub variant: Prop<BattlePassTrackVariant>,
}

/// The looks of [`BattlePassTrack`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BattlePassTrackVariant {
    /// Ink.
    #[default]
    Ink,
    /// Outline.
    Outline,
}

/// What a [`BattlePassTrack`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BattlePassTrackEvent {
    /// A reward was claimed: its level and track, 0 free or 1 premium.
    #[args(level, track)]
    Claim(u32, u32),
}

/// the pass's reward track: each level with its free reward above and premium reward below, the level reached, and keys to claim what is unlocked.
#[component]
pub fn BattlePassTrack(props: BattlePassTrackProps, cx: Scope<BattlePassTrackEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let columns = dynamic(move || stack().variant(StackVariant::Row).children(props.free.get().into_iter().enumerate().map(move |(i, f)| { let k = i as u32;
              let open = k < props.level.get() && !props.claimed.with(|c| c.contains(&k));
              let paid = props.paid.with(|p| p.get(i).cloned().unwrap_or_default());
              card().title(SharedString::from(copy::BP_LEVEL().replace("{n}", &(i + 1).to_string())))
                .variant(match props.variant.get() { BattlePassTrackVariant::Ink => CardVariant::Ink, BattlePassTrackVariant::Outline => CardVariant::Outline })
                .child(button().label(f).variant(ButtonVariant::Outline).size(Size::Small).disabled(!open).on_press(move || cx.emit(BattlePassTrackEvent::Claim(k, 0))))
                .child(button().label(paid).variant(ButtonVariant::Accent).size(Size::Small).disabled(!open || !props.premium.get()).on_press(move || cx.emit(BattlePassTrackEvent::Claim(k, 1))))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    step_indicator().items(Prop::bind(move || props.free.with(|f| (1..=f.len()).map(|n| SharedString::from(n.to_string())).collect::<Vec<_>>()))).value(props.level)
                        .step_label(copy::BP_STEP()).complete(copy::BP_DONE()).current(copy::BP_NOW()).upcoming(copy::BP_NEXT()).variant(StepIndicatorVariant::Numbered).size(Size::Small)
                )
                .child(
                    scroll_area().label(copy::BP_TITLE())
                        .child(
                            columns
                        )
                )
        })
    })
}
