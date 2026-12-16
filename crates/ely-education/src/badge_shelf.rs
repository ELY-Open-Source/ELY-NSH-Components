//! 1031 BadgeShelf: badges a learner can earn: the earned count, each badge as a key lit when earned, and for the badge chosen what it is for and how close the learner is. (compose 06b0671c)

use ely_nsh_base::{CalloutVariant, HeadingVariant, ProgressBarVariant, Size, StackVariant, ToggleChipVariant, callout, heading, progress_bar, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BadgeShelf`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BadgeShelfProps {
    /// The badges.
    #[prop(default)]
    pub badges: Prop<Vec<SharedString>>,
    /// The badges earned.
    #[prop(default)]
    pub earned: Prop<Vec<u32>>,
    /// What each badge is for.
    #[prop(default)]
    pub rules: Prop<Vec<SharedString>>,
    /// How close each is, 0 to 100.
    #[prop(default)]
    pub progress: Prop<Vec<f64>>,
    /// Accent or ink chips.
    #[prop(default)]
    pub variant: Prop<BadgeShelfVariant>,
}

/// The looks of [`BadgeShelf`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BadgeShelfVariant {
    /// Accent.
    #[default]
    Accent,
    /// Ink.
    Ink,
}

/// What a [`BadgeShelf`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BadgeShelfEvent {
    /// A badge was chosen.
    #[args(badge)]
    Select(u32),
}

/// badges a learner can earn: the earned count, each badge as a key lit when earned, and for the badge chosen what it is for and how close the learner is.
#[component]
pub fn BadgeShelf(props: BadgeShelfProps, cx: Scope<BadgeShelfEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0usize);
            let shelf = dynamic(move || {
                let look = match props.variant.get() { BadgeShelfVariant::Accent => ToggleChipVariant::Accent, BadgeShelfVariant::Ink => ToggleChipVariant::Ink };
                let won = props.earned.get();
                stack().variant(StackVariant::Grid).columns(4)
                    .children(props.badges.get().into_iter().enumerate().map(move |(i, b)| toggle_chip().label(b).pressed(won.contains(&(i as u32))).variant(look).size(Size::Small)
                        .on_change(move |_: &bool| { at.set(i); cx.emit(BadgeShelfEvent::Select(i as u32)) })))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(Prop::bind(move || SharedString::from(copy::BS_EARNED().replace("{n}", &props.earned.with(|e| e.len()).to_string()).replace("{total}", &props.badges.with(|b| b.len()).to_string())))).variant(HeadingVariant::Section)
                )
                .child(
                    shelf
                )
                .child(
                    callout().title(Prop::bind(move || props.badges.with(|b| b.get(at.get()).cloned().unwrap_or_default()))).body(Prop::bind(move || props.rules.with(|r| r.get(at.get()).cloned().unwrap_or_default()))).variant(CalloutVariant::Note)
                )
                .child(
                    progress_bar().label(copy::BS_PROGRESS()).value(Prop::bind(move || props.progress.with(|p| p.get(at.get()).copied().unwrap_or(0.0)))).format(copy::BS_FORMAT()).variant(ProgressBarVariant::Scan).size(Size::Small)
                )
        })
    })
}
