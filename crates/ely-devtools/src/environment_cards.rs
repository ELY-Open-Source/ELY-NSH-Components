//! 1188 EnvironmentCards: each environment as a card: the version it runs and when it changed, a health lamp, its response times as a trace, and a key to deploy to it. (compose 82517136)

use ely_nsh_base::{CardVariant, HeadingVariant, Size, StackVariant, StatusDotVariant, card, heading, sparkline, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EnvironmentCards`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EnvironmentCardsProps {
    /// The environments.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The version each runs.
    #[prop(default)]
    pub versions: Prop<Vec<SharedString>>,
    /// When each last changed.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each one: 0 healthy, 1 degraded, 2 down.
    #[prop(default)]
    pub health: Prop<Vec<u32>>,
    /// Each one's recent response times in milliseconds.
    #[prop(default)]
    pub latency: Prop<Vec<Vec<f64>>>,
    /// Outline, ink or rail cards.
    #[prop(default)]
    pub variant: Prop<EnvironmentCardsVariant>,
}

/// The looks of [`EnvironmentCards`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EnvironmentCardsVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Ink.
    Ink,
    /// Railed.
    Rail,
}

/// What a [`EnvironmentCards`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EnvironmentCardsEvent {
    /// A deploy to this environment was asked for.
    #[args(environment)]
    Deploy(u32),
}

/// each environment as a card: the version it runs and when it changed, a health lamp, its response times as a trace, and a key to deploy to it.
#[component]
pub fn EnvironmentCards(props: EnvironmentCardsProps, cx: Scope<EnvironmentCardsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cards = dynamic(move || stack().variant(StackVariant::Grid).columns(3).children(props.names.get().into_iter().enumerate().map(move |(i, n)| { let h = props.health.with(|x| x.get(i).copied().unwrap_or(0).min(2));
                card().title(n).action(copy::EC_DEPLOY())
                    .body(props.versions.with(|v| v.get(i).cloned().unwrap_or_default()))
                    .meta(props.times.with(|t| t.get(i).cloned().unwrap_or_default()))
                    .variant(match props.variant.get() { EnvironmentCardsVariant::Outline => CardVariant::Outline, EnvironmentCardsVariant::Ink => CardVariant::Ink, EnvironmentCardsVariant::Rail => CardVariant::Rail })
                    .on_action(move || cx.emit(EnvironmentCardsEvent::Deploy(i as u32)))
                    .child(status_dot().label(SharedString::from(ely_nsh_base::copy::parts(copy::EC_HEALTH()).into_iter().nth(h as usize).unwrap_or_default())).size(Size::Small)
                        .variant(match h { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, _ => StatusDotVariant::Busy }))
                    .child(sparkline().label(copy::EC_LATENCY()).unit(copy::EC_UNIT()).values(props.latency.with(|l| l.get(i).cloned().unwrap_or_default())).size(Size::Small)) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::EC_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    cards
                )
        })
    })
}
