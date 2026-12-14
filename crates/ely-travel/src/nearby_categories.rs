//! 1817 NearbyCategories: what is near: a search box, and the kinds of place as a column of lit legends stepped by a key. (compose f117ead0)

use ely_nsh_base::{ModeSelectorVariant, SearchFieldVariant, StackVariant, mode_selector, search_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NearbyCategories`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NearbyCategoriesProps {
    /// The kind picked.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Bone or ink legends.
    #[prop(default)]
    pub variant: Prop<NearbyCategoriesVariant>,
}

/// The looks of [`NearbyCategories`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NearbyCategoriesVariant {
    /// Bone legends.
    #[default]
    Bone,
    /// Ink legends.
    Ink,
}

/// What a [`NearbyCategories`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NearbyCategoriesEvent {
    /// Another kind was picked.
    #[args(kind)]
    Pick(u32),
    /// A search was sent.
    #[args(query)]
    Search(String),
}

/// what is near: a search box, and the kinds of place as a column of lit legends stepped by a key.
#[component]
pub fn NearbyCategories(props: NearbyCategoriesProps, cx: Scope<NearbyCategoriesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::NC_SEARCH()).placeholder(copy::NC_PLACEHOLDER()).clear(copy::NC_CLEAR()).variant(SearchFieldVariant::Outline)
                        .on_submit(move |q: &String| cx.emit(NearbyCategoriesEvent::Search(q.clone())))
                )
                .child(
                    mode_selector().label(copy::NC_LABEL()).modes(split(copy::NC_KINDS())).value(props.value).labels(split(copy::NC_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { NearbyCategoriesVariant::Bone => ModeSelectorVariant::Bone, NearbyCategoriesVariant::Ink => ModeSelectorVariant::Ink }))
                        .on_change(move |i: &u32| cx.emit(NearbyCategoriesEvent::Pick(*i)))
                )
        })
    })
}
