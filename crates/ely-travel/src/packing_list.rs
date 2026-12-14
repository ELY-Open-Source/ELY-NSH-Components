//! 1831 PackingList: what to pack: a ring of how much is packed, the items to tick, and a field to add one. (compose f117ead0)

use ely_nsh_base::{CheckboxGroupVariant, ProgressRingVariant, StackVariant, checkbox_group, progress_ring, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PackingList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PackingListProps {
    /// The things to pack.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The things packed.
    #[prop(default)]
    pub packed: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<PackingListVariant>,
}

/// The looks of [`PackingList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PackingListVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Cards,
}

/// What a [`PackingList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PackingListEvent {
    /// The packed set changed.
    #[args(items)]
    Packed(Vec<String>),
    /// An item was added.
    #[args(item)]
    Add(String),
}

/// what to pack: a ring of how much is packed, the items to tick, and a field to add one.
#[component]
pub fn PackingList(props: PackingListProps, cx: Scope<PackingListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let done = signal(props.packed.get_untracked().len());
            effect(move || done.set(props.packed.get().len()));
            stack().variant(StackVariant::Column)
                .child(
                    progress_ring().label(copy::PK_DONE()).value(Prop::bind(move || { let n = props.items.with(|i| i.len()); if n == 0 { 0.0 } else { done.get() as f64 / n as f64 * 100.0 } })).format(copy::PK_READ()).variant(ProgressRingVariant::Segments)
                )
                .child(
                    checkbox_group().label(copy::PK_ITEMS()).items(props.items).value(props.packed)
                        .variant(Prop::bind(move || match props.variant.get() { PackingListVariant::List => CheckboxGroupVariant::List, PackingListVariant::Cards => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| { done.set(v.len()); cx.emit(PackingListEvent::Packed(v.clone())) })
                )
                .child(
                    text_field().label(copy::PK_ADD()).placeholder(copy::PK_ADD_HINT()).on_submit(move |v: &String| cx.emit(PackingListEvent::Add(v.clone())))
                )
        })
    })
}
