//! 2551 SubagentTree: the agents a run spawned as an outline: each agent under the one that started it, with its task, its state and the tokens it used. (compose 56501100)

use ely_nsh_base::{PanelVariant, TreeTableVariant, panel, tree_table};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SubagentTree`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SubagentTreeProps {
    /// Each agent, in outline order.
    #[prop(default)]
    pub agents: Prop<Vec<SharedString>>,
    /// Each agent's depth: 0 for the lead.
    #[prop(default)]
    pub depths: Prop<Vec<u32>>,
    /// Each agent's task.
    #[prop(default)]
    pub tasks: Prop<Vec<SharedString>>,
    /// Each agent's state.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// Tokens each used.
    #[prop(default)]
    pub tokens: Prop<Vec<SharedString>>,
    /// A table or an outline.
    #[prop(default)]
    pub variant: Prop<SubagentTreeVariant>,
}

/// The looks of [`SubagentTree`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SubagentTreeVariant {
    /// A table.
    #[default]
    Table,
    /// An outline.
    Outline,
}

/// What a [`SubagentTree`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SubagentTreeEvent {
    /// An agent was opened.
    #[args(agent)]
    Open(u32),
}

/// the agents a run spawned as an outline: each agent under the one that started it, with its task, its state and the tokens it used.
#[component]
pub fn SubagentTree(props: SubagentTreeProps, cx: Scope<SubagentTreeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |v: Prop<Vec<SharedString>>, i: usize| v.with(|l| l.get(i).cloned().unwrap_or_default());
            panel().title(copy::SA_TITLE()).meta(Prop::bind(move || SharedString::from(props.agents.with(|a| a.len()).to_string()))).variant(PanelVariant::Ruled)
                .child(
                    tree_table().label(copy::SA_TITLE()).columns(split(copy::SA_COLUMNS())).depths(props.depths)
                        .rows(Prop::bind(move || props.agents.with(|a| a.iter().enumerate().map(|(i, n)| vec![n.clone(), at(props.tasks, i), at(props.states, i), at(props.tokens, i)]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { SubagentTreeVariant::Table => TreeTableVariant::Table, SubagentTreeVariant::Outline => TreeTableVariant::Outline }))
                        .on_select(move |i: &u32| cx.emit(SubagentTreeEvent::Open(*i)))
                )
        })
    })
}
