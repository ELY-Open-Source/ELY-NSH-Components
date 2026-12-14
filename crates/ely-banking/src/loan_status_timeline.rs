//! 0561 LoanStatusTimeline: a loan application's progress: its stage stamped, each stage dated on a rail, the loan officer's card to message or call. (compose 4b766c6f)

use ely_nsh_base::{BadgeVariant, PanelVariant, TimelineVariant, UserCardVariant, badge, panel, timeline, user_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoanStatusTimeline`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoanStatusTimelineProps {
    /// The stage reached: sent, papers, underwriting, approved, funded.
    #[prop(default)]
    pub value: Prop<u32>,
    /// When each stage was reached, as the caller writes it.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// The loan officer's name.
    #[prop(default)]
    pub officer: Prop<SharedString>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<LoanStatusTimelineVariant>,
}

/// The looks of [`LoanStatusTimeline`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoanStatusTimelineVariant {
    /// Stops on a rail.
    #[default]
    Rail,
    /// Ruled rows.
    Ledger,
}

/// What a [`LoanStatusTimeline`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoanStatusTimelineEvent {
    /// Messaging the officer was asked for.
    Message,
    /// Calling the officer was asked for.
    Call,
}

/// a loan application's progress: its stage stamped, each stage dated on a rail, the loan officer's card to message or call.
#[component]
pub fn LoanStatusTimeline(props: LoanStatusTimelineProps, cx: Scope<LoanStatusTimelineEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::LT_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    badge().variant(BadgeVariant::Live).label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::LT_STAGES()).into_iter().nth(props.value.get() as usize).unwrap_or_default())))
                )
                .child(
                    timeline().label(copy::LT_TITLE()).events(split(copy::LT_STAGES())).times(props.times).details(split(copy::LT_STAGE_HINTS())).now(copy::LT_NOW()).current(props.value)
                        .variant(Prop::bind(move || match props.variant.get() { LoanStatusTimelineVariant::Rail => TimelineVariant::Rail, LoanStatusTimelineVariant::Ledger => TimelineVariant::Ledger }))
                )
                .child(
                    user_card().name(props.officer).bio(copy::LT_OFFICER()).labels(split(copy::LT_CARD_WORDS())).variant(UserCardVariant::Card)
                        .on_message(move || cx.emit(LoanStatusTimelineEvent::Message))
                        .on_call(move || cx.emit(LoanStatusTimelineEvent::Call))
                )
        })
    })
}
