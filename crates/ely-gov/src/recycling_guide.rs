//! 2510 RecyclingGuide: which bin to use: a field to look an item up, the four bins as tabs with how many items each takes, and the matching items. (compose 5fb7f096)

use ely_nsh_base::{ListVariant, SegmentedNavVariant, StackVariant, list, search_field, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RecyclingGuide`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RecyclingGuideProps {
    /// The items.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// Each item's bin: 0 recyclable, 1 kitchen, 2 hazardous, 3 other.
    #[prop(default)]
    pub bins: Prop<Vec<u32>>,
    /// How to put out each item.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<RecyclingGuideVariant>,
}

/// The looks of [`RecyclingGuide`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RecyclingGuideVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// which bin to use: a field to look an item up, the four bins as tabs with how many items each takes, and the matching items.
#[component]
pub fn RecyclingGuide(props: RecyclingGuideProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let query = signal(SharedString::default());
            let bin = signal(0u32);
            let shown = move || { let q = query.get().to_lowercase(); props.items.with(|it| (0..it.len()).filter(|i| props.bins.with(|b| b.get(*i).copied() == Some(bin.get())) && it[*i].to_lowercase().contains(&q)).collect::<Vec<_>>()) };
            let pick = |v: &Vec<SharedString>, ix: Vec<usize>| ix.into_iter().map(|i| v.get(i).cloned().unwrap_or_default()).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::RG_FIND()).value(Prop::bind(move || query.get())).placeholder(copy::RG_FIND_HINT()).clear(copy::RG_CLEAR())
                        .on_change(move |v: &String| { let q = SharedString::from(v.clone()); let low = q.to_lowercase(); if let Some(b) = props.items.with(|it| it.iter().position(|x| !low.is_empty() && x.to_lowercase().contains(&low))).and_then(|i| props.bins.with(|b| b.get(i).copied())) { bin.set(b) }; query.set(q) })
                )
                .child(
                    segmented_nav().label(copy::RG_BINS()).items(split(copy::RG_BIN_NAMES())).counts(Prop::bind(move || (0..4u32).map(|k| SharedString::from(props.bins.with(|b| b.iter().filter(|x| **x == k).count()).to_string())).collect::<Vec<_>>()))
                        .current(Prop::bind(move || bin.get())).variant(SegmentedNavVariant::Strip).on_change(move |i: &u32| bin.set(*i))
                )
                .child(
                    list().label(copy::RG_ITEMS()).items(Prop::bind(move || props.items.with(|it| pick(it, shown())))).descriptions(Prop::bind(move || props.notes.with(|n| pick(n, shown())))).empty(copy::RG_NONE())
                        .variant(Prop::bind(move || match props.variant.get() { RecyclingGuideVariant::Rows => ListVariant::Rows, RecyclingGuideVariant::Index => ListVariant::Index }))
                )
        })
    })
}
