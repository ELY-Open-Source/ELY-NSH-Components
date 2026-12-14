//! 1709 EfficiencyTips: ways to go further, a page each with a step meter, to swipe through and skip. (compose eaaaed5c)

use ely_nsh_base::{OnboardingPagerVariant, onboarding_pager};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EfficiencyTips`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EfficiencyTipsProps {
    /// The tip shown.
    #[prop(default)]
    pub page: Prop<u32>,
    /// Paper or ink pages.
    #[prop(default)]
    pub variant: Prop<EfficiencyTipsVariant>,
}

/// The looks of [`EfficiencyTips`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EfficiencyTipsVariant {
    /// Paper pages.
    #[default]
    Paper,
    /// Ink pages.
    Ink,
}

/// What a [`EfficiencyTips`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EfficiencyTipsEvent {
    /// Another tip was shown.
    #[args(tip)]
    Change(u32),
    /// The tips were finished or skipped.
    Done,
}

/// ways to go further, a page each with a step meter, to swipe through and skip.
#[component]
pub fn EfficiencyTips(props: EfficiencyTipsProps, cx: Scope<EfficiencyTipsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            onboarding_pager().titles(split(copy::ET_TITLES())).bodies(split(copy::ET_BODIES())).labels(split(copy::ET_WORDS())).value(props.page)
                .variant(Prop::bind(move || match props.variant.get() { EfficiencyTipsVariant::Paper => OnboardingPagerVariant::Paper, EfficiencyTipsVariant::Ink => OnboardingPagerVariant::Ink }))
                .on_change(move |i: &u32| cx.emit(EfficiencyTipsEvent::Change(*i)))
                .on_skip(move || cx.emit(EfficiencyTipsEvent::Done)).on_start(move || cx.emit(EfficiencyTipsEvent::Done))
        })
    })
}
