//! 1761 ServiceAlert: a notice about service: what is wrong and since when, the lines it hits as tags, and keys to see detours or dismiss it. (compose f117ead0)

use ely_nsh_base::{AlertVariant, RelativeTimeVariant, StackVariant, TagVariant, alert, relative_time, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ServiceAlert`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ServiceAlertProps {
    /// What is wrong.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The detail.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The lines hit.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// When it started, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub since: Prop<f64>,
    /// Warning or danger.
    #[prop(default)]
    pub variant: Prop<ServiceAlertVariant>,
}

/// The looks of [`ServiceAlert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ServiceAlertVariant {
    /// A warning.
    #[default]
    Warning,
    /// A closure.
    Danger,
}

/// What a [`ServiceAlert`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ServiceAlertEvent {
    /// See detours was pressed.
    Detours,
    /// It was dismissed.
    Dismiss,
}

/// a notice about service: what is wrong and since when, the lines it hits as tags, and keys to see detours or dismiss it.
#[component]
pub fn ServiceAlert(props: ServiceAlertProps, cx: Scope<ServiceAlertEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let hit = dynamic(move || stack().variant(StackVariant::Row).children(props.lines.get().into_iter().map(|l| tag().label(l).variant(TagVariant::Outline).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(props.title).body(props.body).action(copy::SA_DETOURS()).dismiss(copy::SA_DISMISS())
                        .variant(Prop::bind(move || match props.variant.get() { ServiceAlertVariant::Warning => AlertVariant::Warning, ServiceAlertVariant::Danger => AlertVariant::Danger }))
                        .on_action(move || cx.emit(ServiceAlertEvent::Detours)).on_dismiss(move || cx.emit(ServiceAlertEvent::Dismiss))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            hit
                        )
                        .child(
                            relative_time().time(props.since).label(copy::SA_SINCE()).units(split(copy::SA_UNITS())).variant(RelativeTimeVariant::Stamp)
                        )
                )
        })
    })
}
