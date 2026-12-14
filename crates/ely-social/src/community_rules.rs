//! 1911 CommunityRules: a community's rules to read before joining, in a scroll box with a read gauge; agree wakes once they are read to the end. (compose 514165b9)

use ely_nsh_base::{CaptionVariant, ConsentFormVariant, StackVariant, caption, consent_form, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommunityRules`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommunityRulesProps {
    /// The rules, one paragraph each.
    #[prop(default)]
    pub rules: Prop<Vec<SharedString>>,
    /// A sheet or ink.
    #[prop(default)]
    pub variant: Prop<CommunityRulesVariant>,
}

/// The looks of [`CommunityRules`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommunityRulesVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Ink.
    Ink,
}

/// What a [`CommunityRules`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommunityRulesEvent {
    /// The rules were agreed to.
    Agree,
    /// The rules were declined.
    Decline,
}

/// a community's rules to read before joining, in a scroll box with a read gauge; agree wakes once they are read to the end.
#[component]
pub fn CommunityRules(props: CommunityRulesProps, cx: Scope<CommunityRulesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::RU_COUNT().replace("{n}", &props.rules.with(|r| r.len()).to_string())))).variant(CaptionVariant::Figure)
                )
                .child(
                    consent_form().title(copy::RU_TITLE()).required(copy::RU_REQUIRED()).accept(copy::RU_AGREE()).decline(copy::RU_DECLINE()).hint(copy::RU_HINT())
                        .terms(Prop::bind(move || props.rules.with(|r| r.iter().enumerate().map(|(i, t)| SharedString::from(format!("{}. {t}", i + 1))).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { CommunityRulesVariant::Sheet => ConsentFormVariant::Sheet, CommunityRulesVariant::Ink => ConsentFormVariant::Ink }))
                        .on_accept(move |_: &bool| cx.emit(CommunityRulesEvent::Agree))
                        .on_decline(move || cx.emit(CommunityRulesEvent::Decline))
                )
        })
    })
}
