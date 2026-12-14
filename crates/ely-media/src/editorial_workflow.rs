//! 2054 EditorialWorkflow: where a story stands on its way out: draft, edit, legal, copy and publish as steps, who holds it now, the history of hand-offs, and keys to pass it on or send it back. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, CaptionVariant, Size, StackVariant, TimelineVariant, button, caption, stack, timeline};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EditorialWorkflow`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EditorialWorkflowProps {
    /// The step it is at.
    #[prop(default)]
    pub stage: Prop<u32>,
    /// Who holds each step.
    #[prop(default)]
    pub holders: Prop<Vec<SharedString>>,
    /// When each step was reached.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// A rail or a ledger.
    #[prop(default)]
    pub variant: Prop<EditorialWorkflowVariant>,
}

/// The looks of [`EditorialWorkflow`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EditorialWorkflowVariant {
    /// A rail.
    #[default]
    Rail,
    /// A ledger.
    Ledger,
}

/// What a [`EditorialWorkflow`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EditorialWorkflowEvent {
    /// It was passed to the next step.
    #[args(stage)]
    Advance(u32),
    /// It was sent back a step.
    #[args(stage)]
    Return(u32),
}

/// where a story stands on its way out: draft, edit, legal, copy and publish as steps, who holds it now, the history of hand-offs, and keys to pass it on or send it back.
#[component]
pub fn EditorialWorkflow(props: EditorialWorkflowProps, cx: Scope<EditorialWorkflowEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let last = move || split(copy::EW_STAGES()).len() as u32 - 1;
            stack().variant(StackVariant::Column)
                .child(
                    timeline().label(copy::EW_LABEL()).events(split(copy::EW_STAGES())).times(props.times).details(props.holders).now(copy::EW_NOW()).current(props.stage)
                        .variant(Prop::bind(move || match props.variant.get() { EditorialWorkflowVariant::Rail => TimelineVariant::Rail, EditorialWorkflowVariant::Ledger => TimelineVariant::Ledger }))
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::EW_HOLDER().replace("{name}", &props.holders.with(|h| h.get(props.stage.get() as usize).cloned().unwrap_or_default())))))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::EW_BACK()).variant(ButtonVariant::Outline).size(Size::Small).disabled(Prop::bind(move || props.stage.get() == 0))
                                .on_press(move || cx.emit(EditorialWorkflowEvent::Return(props.stage.get_untracked())))
                        )
                        .child(
                            button().label(copy::EW_NEXT()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || props.stage.get() >= last()))
                                .on_press(move || cx.emit(EditorialWorkflowEvent::Advance(props.stage.get_untracked())))
                        )
                )
        })
    })
}
