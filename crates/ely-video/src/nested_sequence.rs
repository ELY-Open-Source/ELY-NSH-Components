//! 1405 NestedSequence: a sequence inside another: the trail of sequences above it, its clips as a list, and a key to flatten it into its parent. (compose dd463052)

use ely_nsh_base::{BreadcrumbVariant, ButtonVariant, ListVariant, PanelVariant, Size, breadcrumb, button, list, panel};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NestedSequence`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NestedSequenceProps {
    /// The sequences from the top down to this one.
    #[prop(default)]
    pub path: Prop<Vec<SharedString>>,
    /// The clips inside.
    #[prop(default)]
    pub clips: Prop<Vec<SharedString>>,
    /// Each clip's length, as shown.
    #[prop(default)]
    pub lengths: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<NestedSequenceVariant>,
}

/// The looks of [`NestedSequence`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NestedSequenceVariant {
    /// Rows.
    #[default]
    Rows,
    /// Numbered rows.
    Index,
}

/// What a [`NestedSequence`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NestedSequenceEvent {
    /// A sequence above was opened.
    #[args(level)]
    Navigate(u32),
    /// A clip was opened.
    #[args(clip)]
    Open(u32),
    /// Flatten was pressed.
    Flatten,
}

/// a sequence inside another: the trail of sequences above it, its clips as a list, and a key to flatten it into its parent.
#[component]
pub fn NestedSequence(props: NestedSequenceProps, cx: Scope<NestedSequenceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(Prop::bind(move || props.path.with(|p| p.last().cloned().unwrap_or_default()))).meta(copy::NS_META()).variant(PanelVariant::Ruled)
                .child(
                    breadcrumb().items(props.path).label(copy::NS_TRAIL()).expand(copy::NS_EXPAND()).variant(BreadcrumbVariant::Arrow).on_navigate(move |i: &u32| cx.emit(NestedSequenceEvent::Navigate(*i)))
                )
                .child(
                    list().label(copy::NS_LIST()).items(props.clips).descriptions(props.lengths).empty(copy::NS_EMPTY()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { NestedSequenceVariant::Rows => ListVariant::Rows, NestedSequenceVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| cx.emit(NestedSequenceEvent::Open(*i)))
                )
                .child(
                    button().label(copy::NS_FLATTEN()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(NestedSequenceEvent::Flatten))
                )
        })
    })
}
