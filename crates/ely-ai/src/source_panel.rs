//! 2533 SourcePanel: the sources behind an answer: a count, a filter for web pages and files with how many of each, and the list to open one. (compose 20975926)

use ely_nsh_base::{ListVariant, PanelVariant, SegmentedNavVariant, list, panel, segmented_nav};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SourcePanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SourcePanelProps {
    /// Each source's title.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each source's site or folder.
    #[prop(default)]
    pub domains: Prop<Vec<SharedString>>,
    /// Each source's kind: 0 web, 1 file.
    #[prop(default)]
    pub kinds: Prop<Vec<u32>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<SourcePanelVariant>,
}

/// The looks of [`SourcePanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SourcePanelVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`SourcePanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SourcePanelEvent {
    /// A source was opened.
    #[args(source)]
    Open(u32),
    /// A filter was picked.
    #[args(kind)]
    Filter(u32),
}

/// the sources behind an answer: a count, a filter for web pages and files with how many of each, and the list to open one.
#[component]
pub fn SourcePanel(props: SourcePanelProps, cx: Scope<SourcePanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let view = signal(0u32);
            let shown = move || props.kinds.with(|k| (0..props.titles.with(|t| t.len())).filter(|&i| { let v = view.get(); v == 0 || k.get(i).copied().unwrap_or(0) + 1 == v }).collect::<Vec<usize>>());
            let pick = move |v: Prop<Vec<SharedString>>| v.with(|l| shown().into_iter().map(|i| l.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>());
            panel().title(copy::SP_TITLE()).variant(PanelVariant::Ruled)
                .meta(Prop::bind(move || SharedString::from(copy::SP_COUNT().replace("{n}", &props.titles.with(|t| t.len()).to_string()))))
                .child(
                    segmented_nav().label(copy::SP_FILTER()).items(split(copy::SP_KINDS())).current(Prop::bind(move || view.get())).variant(SegmentedNavVariant::Strip)
                        .counts(Prop::bind(move || props.kinds.with(|k| vec![SharedString::from(k.len().to_string()), SharedString::from(k.iter().filter(|&&x| x == 0).count().to_string()), SharedString::from(k.iter().filter(|&&x| x == 1).count().to_string())])))
                        .on_change(move |i: &u32| { view.set(*i); cx.emit(SourcePanelEvent::Filter(*i)) })
                )
                .child(
                    list().label(copy::SP_LIST()).items(Prop::bind(move || pick(props.titles))).descriptions(Prop::bind(move || pick(props.domains))).empty(copy::SP_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { SourcePanelVariant::Rows => ListVariant::Rows, SourcePanelVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| if let Some(&n) = shown().get(*i as usize) { cx.emit(SourcePanelEvent::Open(n as u32)) })
                )
        })
    })
}
