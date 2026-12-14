//! 2565 ToolRegistry: the tools an agent can call: a search over them, each tool with where it comes from, its calls this week and its state, and a key to add one. (compose 56501100)

use ely_nsh_base::{ButtonVariant, DataTableVariant, Size, StackVariant, button, data_table, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ToolRegistry`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ToolRegistryProps {
    /// Each tool.
    #[prop(default)]
    pub tools: Prop<Vec<SharedString>>,
    /// Where each comes from.
    #[prop(default)]
    pub sources: Prop<Vec<SharedString>>,
    /// Each tool's calls this week.
    #[prop(default)]
    pub calls: Prop<Vec<SharedString>>,
    /// Each tool's state.
    #[prop(default)]
    pub states: Prop<Vec<SharedString>>,
    /// Outline, striped or ledger.
    #[prop(default)]
    pub variant: Prop<ToolRegistryVariant>,
}

/// The looks of [`ToolRegistry`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ToolRegistryVariant {
    /// Outline.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ToolRegistry`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolRegistryEvent {
    /// A tool was opened.
    #[args(tool)]
    Open(u32),
    /// Add was pressed.
    Add,
    /// A search was run.
    #[args(query)]
    Search(String),
}

/// the tools an agent can call: a search over them, each tool with where it comes from, its calls this week and its state, and a key to add one.
#[component]
pub fn ToolRegistry(props: ToolRegistryProps, cx: Scope<ToolRegistryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = move |v: Prop<Vec<SharedString>>, i: usize| v.with(|l| l.get(i).cloned().unwrap_or_default());
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            search_field().label(copy::TR_SEARCH()).placeholder(copy::TR_HINT()).clear(copy::TR_CLEAR()).size(Size::Small).on_submit(move |q: &String| cx.emit(ToolRegistryEvent::Search(q.clone())))
                        )
                        .child(
                            button().label(copy::TR_ADD()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ToolRegistryEvent::Add))
                        )
                )
                .child(
                    data_table().label(copy::TR_TITLE()).columns(split(copy::TR_COLUMNS())).empty(copy::TR_EMPTY()).sort(copy::TR_SORT()).size(Size::Small)
                        .rows(Prop::bind(move || props.tools.with(|t| t.iter().enumerate().map(|(i, n)| vec![n.clone(), at(props.sources, i), at(props.calls, i), at(props.states, i)]).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ToolRegistryVariant::Outline => DataTableVariant::Outline, ToolRegistryVariant::Striped => DataTableVariant::Striped, ToolRegistryVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ToolRegistryEvent::Open(*i)))
                )
        })
    })
}
