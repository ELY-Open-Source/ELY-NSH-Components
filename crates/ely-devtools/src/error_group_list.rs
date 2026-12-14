//! 1204 ErrorGroupList: errors grouped by cause: a find field, and a card per group with its message, how many events and users it hit, its trend, a key to open it and a key to resolve it. (compose 849b3d11)

use ely_nsh_base::{ButtonVariant, CardVariant, Size, SparklineVariant, StackVariant, button, card, search_field, sparkline, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ErrorGroupList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ErrorGroupListProps {
    /// Each group's error type.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each group's message.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Events in each group.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// Users each group hit.
    #[prop(default)]
    pub users: Prop<Vec<u32>>,
    /// Each group's events per hour.
    #[prop(default)]
    pub trends: Prop<Vec<Vec<f64>>>,
    /// Outline, ink or rail cards.
    #[prop(default)]
    pub variant: Prop<ErrorGroupListVariant>,
}

/// The looks of [`ErrorGroupList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ErrorGroupListVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Ink.
    Ink,
    /// Railed.
    Rail,
}

/// What a [`ErrorGroupList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ErrorGroupListEvent {
    /// A group was opened.
    #[args(group)]
    Open(u32),
    /// A group was resolved.
    #[args(group)]
    Resolve(u32),
}

/// errors grouped by cause: a find field, and a card per group with its message, how many events and users it hit, its trend, a key to open it and a key to resolve it.
#[component]
pub fn ErrorGroupList(props: ErrorGroupListProps, cx: Scope<ErrorGroupListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let query = signal(String::new());
            let keep = move || props.titles.with(|t| props.messages.with(|m| t.iter().enumerate().filter(|(i, x)| query.with(|q| { let q = q.to_lowercase(); q.is_empty() || x.to_lowercase().contains(&q) || m.get(*i).is_some_and(|y| y.to_lowercase().contains(&q)) })).map(|(i, _)| i).collect::<Vec<_>>()));
            let cards = dynamic(move || stack().variant(StackVariant::Column).children(keep().into_iter().map(move |i| card()
                .title(props.titles.with(|t| t[i].clone())).body(props.messages.with(|m| m.get(i).cloned().unwrap_or_default())).action(copy::EG_RESOLVE())
                .meta(SharedString::from(copy::EG_META().replace("{n}", &props.counts.with(|c| c.get(i).copied().unwrap_or(0)).to_string()).replace("{users}", &props.users.with(|u| u.get(i).copied().unwrap_or(0)).to_string())))
                .variant(match props.variant.get() { ErrorGroupListVariant::Outline => CardVariant::Outline, ErrorGroupListVariant::Ink => CardVariant::Ink, ErrorGroupListVariant::Rail => CardVariant::Rail })
                .on_action(move || cx.emit(ErrorGroupListEvent::Resolve(i as u32)))
                .child(sparkline().label(copy::EG_TREND()).unit(copy::EG_UNIT()).values(props.trends.with(|t| t.get(i).cloned().unwrap_or_default())).variant(SparklineVariant::Bars).size(Size::Small))
                .child(button().label(copy::EG_OPEN()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(ErrorGroupListEvent::Open(i as u32)))))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::EG_FIND()).placeholder(copy::EG_FIND_HINT()).clear(copy::EG_CLEAR()).size(Size::Small).on_change(move |v: &String| query.set(v.clone()))
                )
                .child(
                    cards
                )
        })
    })
}
