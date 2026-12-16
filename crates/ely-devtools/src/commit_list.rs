//! 1163 CommitList: a branch's history, newest first: a find field over messages and authors, the commits on a rail with author and hash under each, and a key for older ones. (compose 82517136)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, TimelineVariant, button, search_field, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommitList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommitListProps {
    /// Each commit's message, newest first.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Each commit's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// Each commit's short hash.
    #[prop(default)]
    pub hashes: Prop<Vec<SharedString>>,
    /// When each was made.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Rail or ledger.
    #[prop(default)]
    pub variant: Prop<CommitListVariant>,
}

/// The looks of [`CommitList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommitListVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`CommitList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommitListEvent {
    /// A commit was opened: its index.
    #[args(commit)]
    Open(u32),
    /// Older commits were asked for.
    More,
}

/// a branch's history, newest first: a find field over messages and authors, the commits on a rail with author and hash under each, and a key for older ones.
#[component]
pub fn CommitList(props: CommitListProps, cx: Scope<CommitListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let keep = move || props.messages.with(|m| props.authors.with(|a| m.iter().enumerate().filter(|(i, x)| query.with(|q| { let q = q.to_lowercase(); q.is_empty() || x.to_lowercase().contains(&q) || a.get(*i).is_some_and(|w| w.to_lowercase().contains(&q)) })).map(|(i, _)| i).collect::<Vec<_>>()));
            let pick = move |v: &Vec<SharedString>, i: usize| v.get(i).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::CM_FIND()).placeholder(copy::CM_FIND_HINT()).clear(copy::CM_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    timeline().label(copy::CM_LABEL()).now(copy::CM_HEAD()).current(0)
                        .events(Prop::bind(move || props.messages.with(|m| keep().into_iter().map(|i| pick(m, i)).collect::<Vec<_>>())))
                        .times(Prop::bind(move || props.times.with(|t| keep().into_iter().map(|i| pick(t, i)).collect::<Vec<_>>())))
                        .details(Prop::bind(move || props.authors.with(|a| props.hashes.with(|h| keep().into_iter().map(|i| SharedString::from(copy::CM_DETAIL().replace("{author}", &pick(a, i)).replace("{hash}", &pick(h, i)))).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { CommitListVariant::Rail => TimelineVariant::Rail, CommitListVariant::Ledger => TimelineVariant::Ledger }))
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { cx.emit(CommitListEvent::Open(*at as u32)) } })
                )
                .child(
                    button().label(copy::CM_MORE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(CommitListEvent::More))
                )
        })
    })
}
