//! 1230 SlowQueryList: the queries that cost the most: a sort by mean time or by calls, the queries with their mean and calls, and the chosen query's text. (compose 849b3d11)

use ely_nsh_base::{CodeBlockVariant, ListVariant, Size, StackVariant, code_block, list, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SlowQueryList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SlowQueryListProps {
    /// The query texts.
    #[prop(default)]
    pub queries: Prop<Vec<SharedString>>,
    /// Each query's mean time in milliseconds.
    #[prop(default)]
    pub means: Prop<Vec<f64>>,
    /// How often each ran.
    #[prop(default)]
    pub calls: Prop<Vec<u32>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<SlowQueryListVariant>,
}

/// The looks of [`SlowQueryList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SlowQueryListVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`SlowQueryList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SlowQueryListEvent {
    /// A query was opened.
    #[args(query)]
    Select(u32),
}

/// the queries that cost the most: a sort by mean time or by calls, the queries with their mean and calls, and the chosen query's text.
#[component]
pub fn SlowQueryList(props: SlowQueryListProps, cx: Scope<SlowQueryListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let by = signal(0u32);
            let at = signal(None::<usize>);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let order = move || props.means.with(|m| props.calls.with(|c| { let mut o = (0..m.len()).collect::<Vec<_>>(); if by.get() == 0 { o.sort_by(|a, b| m[*b].total_cmp(&m[*a])) } else { o.sort_by_key(|i| std::cmp::Reverse(c.get(*i).copied().unwrap_or(0))) } o }));
            let chosen = move || at.get().or_else(|| order().first().copied()).unwrap_or(0);
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::SL_SORT()).items(split(copy::SL_SORTS())).value(Prop::bind(move || by.get())).size(Size::Small).on_change(move |i: &u32| by.set(*i))
                )
                .child(
                    list().label(copy::SL_LABEL()).empty(copy::SL_NONE()).size(Size::Small)
                        .items(Prop::bind(move || props.queries.with(|q| order().into_iter().map(|i| SharedString::from(q[i].lines().next().unwrap_or_default().to_string())).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.means.with(|m| props.calls.with(|c| order().into_iter().map(|i| SharedString::from(copy::SL_LINE().replace("{ms}", &format!("{:.0}", m[i])).replace("{n}", &c.get(i).copied().unwrap_or(0).to_string()))).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { SlowQueryListVariant::Rows => ListVariant::Rows, SlowQueryListVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| { if let Some(x) = order().get(*i as usize).copied() { at.set(Some(x)); cx.emit(SlowQueryListEvent::Select(x as u32)) } })
                )
                .child(
                    code_block().title(copy::SL_QUERY()).copy(copy::SL_COPY()).variant(CodeBlockVariant::Bare).code(Prop::bind(move || props.queries.with(|q| q.get(chosen()).cloned().unwrap_or_default())))
                )
        })
    })
}
