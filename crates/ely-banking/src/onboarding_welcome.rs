//! 0570 OnboardingWelcome: the first screens of a new account: the bank's lockup over pages that say what it offers, skipped or started. (compose 4b766c6f)

use ely_nsh_base::{LogoVariant, OnboardingPagerVariant, StackVariant, logo, onboarding_pager, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OnboardingWelcome`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OnboardingWelcomeProps {
    /// The bank's mark.
    #[prop(default)]
    pub bank: Prop<SharedString>,
    /// Paper or ink pages.
    #[prop(default)]
    pub variant: Prop<OnboardingWelcomeVariant>,
}

/// The looks of [`OnboardingWelcome`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OnboardingWelcomeVariant {
    /// Paper pages.
    #[default]
    Paper,
    /// Ink pages.
    Ink,
}

/// What a [`OnboardingWelcome`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OnboardingWelcomeEvent {
    /// Opening an account was started.
    Start,
    /// The pages were skipped.
    Skip,
}

/// the first screens of a new account: the bank's lockup over pages that say what it offers, skipped or started.
#[component]
pub fn OnboardingWelcome(props: OnboardingWelcomeProps, cx: Scope<OnboardingWelcomeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let page = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Center)
                .child(
                    logo().mark(props.bank).tagline(copy::OW_TAGLINE()).label(props.bank).variant(LogoVariant::Lockup)
                )
                .child(
                    onboarding_pager().titles(split(copy::OW_TITLES())).bodies(split(copy::OW_BODIES())).labels(split(copy::OW_WORDS())).value(Prop::bind(move || page.get()))
                        .variant(Prop::bind(move || match props.variant.get() { OnboardingWelcomeVariant::Paper => OnboardingPagerVariant::Paper, OnboardingWelcomeVariant::Ink => OnboardingPagerVariant::Ink }))
                        .on_change(move |i: &u32| page.set(*i))
                        .on_start(move || cx.emit(OnboardingWelcomeEvent::Start))
                        .on_skip(move || cx.emit(OnboardingWelcomeEvent::Skip))
                )
        })
    })
}
