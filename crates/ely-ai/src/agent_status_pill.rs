//! 2560 AgentStatusPill: an agent's state at a glance: a dot for idle, running, waiting or failed, and a key that shows what it is doing. (compose 20975926)

use ely_nsh_base::{Size, StackVariant, StatusDotVariant, TooltipVariant, stack, status_dot, tooltip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AgentStatusPill`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AgentStatusPillProps {
    /// 0 idle, 1 running, 2 waiting, 3 failed.
    #[prop(default)]
    pub state: Prop<u32>,
    /// What it is doing.
    #[prop(default)]
    pub task: Prop<SharedString>,
    /// Ink or outline.
    #[prop(default)]
    pub variant: Prop<AgentStatusPillVariant>,
}

/// The looks of [`AgentStatusPill`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AgentStatusPillVariant {
    /// Ink.
    #[default]
    Ink,
    /// Outline.
    Outline,
}

/// an agent's state at a glance: a dot for idle, running, waiting or failed, and a key that shows what it is doing.
#[component]
pub fn AgentStatusPill(props: AgentStatusPillProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let word = move || split(copy::AS_STATES()).get(props.state.get() as usize).cloned().unwrap_or_default();
            stack().variant(StackVariant::Row)
                .child(
                    status_dot().label(Prop::bind(word)).size(Size::Small)
                        .variant(Prop::bind(move || match props.state.get() { 1 => StatusDotVariant::Online, 2 => StatusDotVariant::Busy, 3 => StatusDotVariant::Offline, _ => StatusDotVariant::Idle }))
                )
                .child(
                    tooltip().label(Prop::bind(word)).text(props.task).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { AgentStatusPillVariant::Ink => TooltipVariant::Ink, AgentStatusPillVariant::Outline => TooltipVariant::Outline }))
                )
        })
    })
}
