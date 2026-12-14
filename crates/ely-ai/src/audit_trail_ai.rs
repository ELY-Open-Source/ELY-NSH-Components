//! 2629 AuditTrailAi: the audit trail of AI actions: a search, each action on a timeline with when and who, and a key to export it. (compose 56501100)

use ely_nsh_base::{ButtonVariant, Size, StackVariant, TimelineVariant, button, search_field, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AuditTrailAi`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AuditTrailAiProps {
    /// Each action.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// When each happened.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Who or what did each.
    #[prop(default)]
    pub actors: Prop<Vec<SharedString>>,
    /// A ledger or a rail.
    #[prop(default)]
    pub variant: Prop<AuditTrailAiVariant>,
}

/// The looks of [`AuditTrailAi`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AuditTrailAiVariant {
    /// A ledger.
    #[default]
    Ledger,
    /// A rail.
    Rail,
}

/// What a [`AuditTrailAi`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AuditTrailAiEvent {
    /// A search was run.
    #[args(query)]
    Search(String),
    /// Export was pressed.
    Export,
    /// An action was opened.
    #[args(event)]
    Open(u32),
}

/// the audit trail of AI actions: a search, each action on a timeline with when and who, and a key to export it.
#[component]
pub fn AuditTrailAi(props: AuditTrailAiProps, cx: Scope<AuditTrailAiEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            search_field().label(copy::AU_SEARCH()).placeholder(copy::AU_HINT()).clear(copy::AU_CLEAR()).size(Size::Small).on_submit(move |q: &String| cx.emit(AuditTrailAiEvent::Search(q.clone())))
                        )
                        .child(
                            button().label(copy::AU_EXPORT()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(AuditTrailAiEvent::Export))
                        )
                )
                .child(
                    timeline().label(copy::AU_TITLE()).events(props.events).times(props.times).details(props.actors).now(copy::AU_LATEST()).current(Prop::bind(move || props.events.with(|e| e.len().saturating_sub(1)) as u32))
                        .variant(Prop::bind(move || match props.variant.get() { AuditTrailAiVariant::Ledger => TimelineVariant::Ledger, AuditTrailAiVariant::Rail => TimelineVariant::Rail }))
                        .on_select(move |i: &u32| cx.emit(AuditTrailAiEvent::Open(*i)))
                )
        })
    })
}
