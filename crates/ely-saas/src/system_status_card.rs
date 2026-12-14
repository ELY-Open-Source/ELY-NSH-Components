//! 1073 SystemStatusCard: whether the product's services are up: a lamp and state word per service, the uptime trace, and a link to the public status page. (compose 3f0af7ff)

use ely_nsh_base::{PanelVariant, Size, StackVariant, StatusDotVariant, TextVariant, link, panel, sparkline, stack, status_dot, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SystemStatusCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SystemStatusCardProps {
    /// The services.
    #[prop(default)]
    pub services: Prop<Vec<SharedString>>,
    /// Each service's state: 0 operational, 1 degraded, 2 outage, 3 maintenance.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Daily uptime percent, oldest first.
    #[prop(default)]
    pub uptime: Prop<Vec<f64>>,
    /// A ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<SystemStatusCardVariant>,
}

/// The looks of [`SystemStatusCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SystemStatusCardVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
}

/// What a [`SystemStatusCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SystemStatusCardEvent {
    /// The status page was asked for.
    Open,
}

/// whether the product's services are up: a lamp and state word per service, the uptime trace, and a link to the public status page.
#[component]
pub fn SystemStatusCard(props: SystemStatusCardProps, cx: Scope<SystemStatusCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let word = |s: u32| ely_nsh_base::copy::parts(copy::SS_STATES()).into_iter().nth(s as usize).unwrap_or_default();
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.services.get().into_iter().enumerate().map(|(i, name)| { let s = props.states.with(|v| v.get(i).copied().unwrap_or(0)); stack().variant(StackVariant::Row)
                .child(status_dot().label(word(s)).size(Size::Small).variant(match s { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                .child(text().text(name)).child(text().text(word(s)).variant(TextVariant::Muted)) })).into_element());
            panel().title(copy::SS_TITLE())
                .meta(Prop::bind(move || SharedString::from(if props.states.with(|s| s.iter().all(|x| *x == 0)) { copy::SS_ALL_UP() } else { copy::SS_ISSUES() })))
                .variant(Prop::bind(move || match props.variant.get() { SystemStatusCardVariant::Ruled => PanelVariant::Ruled, SystemStatusCardVariant::Ink => PanelVariant::Ink }))
                .child(
                    rows
                )
                .child(
                    sparkline().label(copy::SS_UPTIME()).values(props.uptime).unit("%").size(Size::Small)
                )
                .child(
                    link().text(copy::SS_OPEN()).on_press(move || cx.emit(SystemStatusCardEvent::Open))
                )
        })
    })
}
