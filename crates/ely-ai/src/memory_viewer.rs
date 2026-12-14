//! 2574 MemoryViewer: what the agent remembers: a search, a switch between all, your and project memories, and each memory with when it was saved. (compose 56501100)

use ely_nsh_base::{ListVariant, Size, StackVariant, list, search_field, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MemoryViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MemoryViewerProps {
    /// Each memory.
    #[prop(default)]
    pub memories: Prop<Vec<SharedString>>,
    /// Each memory's scope: 0 you, 1 project.
    #[prop(default)]
    pub scopes: Prop<Vec<u32>>,
    /// When each was saved.
    #[prop(default)]
    pub dates: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<MemoryViewerVariant>,
}

/// The looks of [`MemoryViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MemoryViewerVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`MemoryViewer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MemoryViewerEvent {
    /// A memory was opened.
    #[args(memory)]
    Open(u32),
}

/// what the agent remembers: a search, a switch between all, your and project memories, and each memory with when it was saved.
#[component]
pub fn MemoryViewer(props: MemoryViewerProps, cx: Scope<MemoryViewerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let scope = signal(0u32);
            let query = signal(String::new());
            let shown = move || { let v = scope.get(); let q = query.get().to_lowercase(); props.memories.with(|m| props.scopes.with(|s| (0..m.len()).filter(|&i| (v == 0 || s.get(i).copied().unwrap_or(0) + 1 == v) && m[i].to_lowercase().contains(&q)).collect::<Vec<usize>>())) };
            let pick = move |v: Prop<Vec<SharedString>>| v.with(|l| shown().into_iter().map(|i| l.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::MV_SEARCH()).placeholder(copy::MV_HINT()).clear(copy::MV_CLEAR()).size(Size::Small).on_change(move |q: &String| query.set(q.clone()))
                )
                .child(
                    segmented_control().label(copy::MV_SCOPE()).items(split(copy::MV_SCOPES())).value(Prop::bind(move || scope.get())).size(Size::Small).on_change(move |i: &u32| scope.set(*i))
                )
                .child(
                    list().label(copy::MV_TITLE()).items(Prop::bind(move || pick(props.memories))).descriptions(Prop::bind(move || pick(props.dates))).empty(copy::MV_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { MemoryViewerVariant::Rows => ListVariant::Rows, MemoryViewerVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| if let Some(&n) = shown().get(*i as usize) { cx.emit(MemoryViewerEvent::Open(n as u32)) })
                )
        })
    })
}
