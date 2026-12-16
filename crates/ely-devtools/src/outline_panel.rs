//! 1258 OutlinePanel: the symbols in a file: chips to keep some kinds, and the symbols in file order with their kind and line. (compose 82517136)

use ely_nsh_base::{ChipSelectVariant, ListVariant, Size, StackVariant, chip_select, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OutlinePanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OutlinePanelProps {
    /// The symbols, in file order.
    #[prop(default)]
    pub symbols: Prop<Vec<SharedString>>,
    /// Each symbol's kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each symbol's line.
    #[prop(default)]
    pub lines: Prop<Vec<u32>>,
    /// An index or rows.
    #[prop(default)]
    pub variant: Prop<OutlinePanelVariant>,
}

/// The looks of [`OutlinePanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OutlinePanelVariant {
    /// An index.
    #[default]
    Index,
    /// Rows.
    Rows,
}

/// What a [`OutlinePanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OutlinePanelEvent {
    /// The editor was sent to a symbol's line.
    #[args(line)]
    Jump(u32),
}

/// the symbols in a file: chips to keep some kinds, and the symbols in file order with their kind and line.
#[component]
pub fn OutlinePanel(props: OutlinePanelProps, cx: Scope<OutlinePanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<String>::new());
            let kinds = move || props.kinds.with(|k| k.iter().enumerate().filter(|(i, x)| !k[..*i].contains(x)).map(|(_, x)| x.clone()).collect::<Vec<_>>());
            let keep = move || props.kinds.with(|k| (0..props.symbols.with(|s| s.len())).filter(|i| picked.with(|p| p.is_empty() || p.iter().any(|x| k.get(*i).is_some_and(|y| x.as_str() == y.as_ref())))).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::OL_KINDS()).items(Prop::bind(kinds)).variant(ChipSelectVariant::Accent).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    list().label(copy::OL_LABEL()).empty(copy::OL_NONE()).size(Size::Small)
                        .items(Prop::bind(move || props.symbols.with(|s| keep().into_iter().map(|i| s[i].clone()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || props.kinds.with(|k| props.lines.with(|l| keep().into_iter().map(|i| SharedString::from(copy::OL_LINE().replace("{kind}", &k.get(i).cloned().unwrap_or_default()).replace("{line}", &l.get(i).copied().unwrap_or(0).to_string()))).collect::<Vec<_>>()))))
                        .variant(Prop::bind(move || match props.variant.get() { OutlinePanelVariant::Index => ListVariant::Index, OutlinePanelVariant::Rows => ListVariant::Rows }))
                        .on_select(move |i: &u32| { if let Some(x) = keep().get(*i as usize) { cx.emit(OutlinePanelEvent::Jump(props.lines.with(|l| l.get(*x).copied().unwrap_or(0)))) } })
                )
        })
    })
}
