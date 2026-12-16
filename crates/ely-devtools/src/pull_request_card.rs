//! 1166 PullRequestCard: a pull request at a glance: title, number and author, its state, the reviewers, the comment count, how many checks pass, and a key to open it. (compose 82517136)

use ely_nsh_base::{BadgeVariant, CardVariant, Size, StackVariant, avatar_group, badge, card, indicator, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PullRequestCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PullRequestCardProps {
    /// The pull request's title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its number.
    #[prop(default)]
    pub number: Prop<u32>,
    /// Who opened it.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// 0 open, 1 draft, 2 merged, 3 closed.
    #[prop(default)]
    pub state: Prop<u32>,
    /// The reviewers.
    #[prop(default)]
    pub reviewers: Prop<Vec<SharedString>>,
    /// Checks passing, then checks in all.
    #[prop(default)]
    pub checks: Prop<Vec<u32>>,
    /// How many comments it has.
    #[prop(default)]
    pub comments: Prop<u32>,
    /// Outline or rail.
    #[prop(default)]
    pub variant: Prop<PullRequestCardVariant>,
}

/// The looks of [`PullRequestCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PullRequestCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A railed card.
    Rail,
}

/// What a [`PullRequestCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PullRequestCardEvent {
    /// The pull request was opened.
    Open,
}

/// a pull request at a glance: title, number and author, its state, the reviewers, the comment count, how many checks pass, and a key to open it.
#[component]
pub fn PullRequestCard(props: PullRequestCardProps, cx: Scope<PullRequestCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let word = move || SharedString::from(ely_nsh_base::copy::parts(copy::PR_STATES()).into_iter().nth(props.state.get().min(3) as usize).unwrap_or_default());
            let pass = move || props.checks.with(|c| match (c.first(), c.get(1)) { (Some(p), Some(t)) if *t > 0 => *p as f64 * 100.0 / *t as f64, _ => 0.0 });
            card().title(props.title).meta(Prop::bind(word)).action(copy::PR_OPEN())
                .body(Prop::bind(move || SharedString::from(copy::PR_BY().replace("{n}", &props.number.get().to_string()).replace("{author}", &props.author.get()))))
                .variant(Prop::bind(move || match props.variant.get() { PullRequestCardVariant::Outline => CardVariant::Outline, PullRequestCardVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(PullRequestCardEvent::Open))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(Prop::bind(word)).size(Size::Small)
                                .variant(Prop::bind(move || match props.state.get() { 0 => BadgeVariant::Accent, 1 => BadgeVariant::Outline, 2 => BadgeVariant::Ink, _ => BadgeVariant::Live }))
                        )
                        .child(
                            indicator().label(copy::PR_COMMENTS()).count(props.comments).max(99).announce(copy::PR_COMMENTS_SAY()).size(Size::Small)
                        )
                        .child(
                            avatar_group().names(props.reviewers).label(copy::PR_REVIEWERS()).max(3).overflow(copy::PR_MORE()).more(copy::PR_MORE_SAY()).size(Size::Small)
                        )
                )
                .child(
                    progress_bar().label(copy::PR_CHECKS()).value(Prop::bind(pass)).format(copy::PR_CHECKS_FORMAT()).size(Size::Small)
                )
        })
    })
}
