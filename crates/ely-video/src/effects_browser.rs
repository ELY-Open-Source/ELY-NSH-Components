//! 1420 EffectsBrowser: the effects to add: a search, the groups with their counts, and the effects in the group with what each does. (compose dd463052)

use ely_nsh_base::{ListVariant, SearchFieldVariant, SegmentedNavVariant, Size, StackVariant, list, search_field, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EffectsBrowser`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EffectsBrowserProps {
    /// The effect groups.
    #[prop(default)]
    pub groups: Prop<Vec<SharedString>>,
    /// How many effects each group holds, as shown.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The effects in the group on show.
    #[prop(default)]
    pub effects: Prop<Vec<SharedString>>,
    /// A line under each effect.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Strip or open groups.
    #[prop(default)]
    pub variant: Prop<EffectsBrowserVariant>,
}

/// The looks of [`EffectsBrowser`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EffectsBrowserVariant {
    /// A strip of groups.
    #[default]
    Strip,
    /// Open groups.
    Open,
}

/// What a [`EffectsBrowser`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EffectsBrowserEvent {
    /// The search changed.
    #[args(query)]
    Search(String),
    /// Another group was shown.
    #[args(group)]
    Group(u32),
    /// An effect was added.
    #[args(effect)]
    Add(u32),
}

/// the effects to add: a search, the groups with their counts, and the effects in the group with what each does.
#[component]
pub fn EffectsBrowser(props: EffectsBrowserProps, cx: Scope<EffectsBrowserEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    search_field().label(copy::EB_SEARCH()).placeholder(copy::EB_PLACEHOLDER()).clear(copy::EB_CLEAR()).variant(SearchFieldVariant::Quiet).size(Size::Small).on_change(move |q: &String| cx.emit(EffectsBrowserEvent::Search(q.clone())))
                )
                .child(
                    segmented_nav().label(copy::EB_GROUPS()).items(props.groups).counts(props.counts).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { EffectsBrowserVariant::Strip => SegmentedNavVariant::Strip, EffectsBrowserVariant::Open => SegmentedNavVariant::Open }))
                        .on_change(move |i: &u32| cx.emit(EffectsBrowserEvent::Group(*i)))
                )
                .child(
                    list().label(copy::EB_LIST()).items(props.effects).descriptions(props.details).empty(copy::EB_EMPTY()).variant(ListVariant::Index).size(Size::Small).on_select(move |i: &u32| cx.emit(EffectsBrowserEvent::Add(*i)))
                )
        })
    })
}
