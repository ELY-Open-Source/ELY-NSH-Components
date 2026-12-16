//! 2552 ApprovalRequest: an action waiting on you: what the agent wants to do at what risk, the tool, target and cost, a key to deny and a key held down to approve. (compose 20975926)

use ely_nsh_base::{AlertVariant, ButtonVariant, DescriptionListVariant, HoldButtonVariant, StackVariant, alert, button, description_list, hold_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApprovalRequest`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApprovalRequestProps {
    /// What the agent wants to do.
    #[prop(default)]
    pub action: Prop<SharedString>,
    /// Why.
    #[prop(default)]
    pub detail: Prop<SharedString>,
    /// 0 low, 1 medium, 2 high.
    #[prop(default)]
    pub risk: Prop<u32>,
    /// The tool, the target and the cost.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<ApprovalRequestVariant>,
}

/// The looks of [`ApprovalRequest`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApprovalRequestVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`ApprovalRequest`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApprovalRequestEvent {
    /// It was approved.
    Approve,
    /// It was denied.
    Deny,
}

/// an action waiting on you: what the agent wants to do at what risk, the tool, target and cost, a key to deny and a key held down to approve.
#[component]
pub fn ApprovalRequest(props: ApprovalRequestProps, cx: Scope<ApprovalRequestEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(props.action).body(props.detail)
                        .variant(Prop::bind(move || match props.risk.get() { 0 => AlertVariant::Info, 1 => AlertVariant::Warning, _ => AlertVariant::Danger }))
                )
                .child(
                    description_list().title(copy::AR_TITLE()).terms(split(copy::AR_TERMS())).details(props.facts)
                        .variant(Prop::bind(move || match props.variant.get() { ApprovalRequestVariant::Rows => DescriptionListVariant::Rows, ApprovalRequestVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::AR_DENY()).variant(ButtonVariant::Outline).on_press(move || cx.emit(ApprovalRequestEvent::Deny))
                        )
                        .child(
                            hold_button().label(copy::AR_APPROVE()).on_confirm(move || cx.emit(ApprovalRequestEvent::Approve))
                                .variant(Prop::bind(move || if props.risk.get() >= 2 { HoldButtonVariant::Emergency } else { HoldButtonVariant::Confirm }))
                        )
                )
        })
    })
}
