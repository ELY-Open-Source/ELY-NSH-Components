//! 1877 FeedTabs: the views of a feed as numbered segments with their new-post counts, and a key that tunes what the feed shows. (compose 514165b9)

use ely_nsh_base::{IconButtonVariant, IconGlyph, SegmentedNavVariant, StackVariant, icon_button, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FeedTabs`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FeedTabsProps {
    /// The views.
    #[prop(default)]
    pub tabs: Prop<Vec<SharedString>>,
    /// Each view's new posts, as shown.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The view shown.
    #[prop(default)]
    pub current: Prop<u32>,
    /// A strip or open segments.
    #[prop(default)]
    pub variant: Prop<FeedTabsVariant>,
}

/// The looks of [`FeedTabs`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FeedTabsVariant {
    /// A strip.
    #[default]
    Strip,
    /// Open segments.
    Open,
}

/// What a [`FeedTabs`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FeedTabsEvent {
    /// Another view was chosen.
    #[args(tab)]
    Change(u32),
    /// The tune key was pressed.
    Tune,
}

/// the views of a feed as numbered segments with their new-post counts, and a key that tunes what the feed shows.
#[component]
pub fn FeedTabs(props: FeedTabsProps, cx: Scope<FeedTabsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(props.current.get_untracked());
            effect(move || at.set(props.current.get()));
            stack().variant(StackVariant::Row)
                .child(
                    segmented_nav().label(copy::FT_LABEL()).items(props.tabs).counts(props.counts).current(at)
                        .variant(Prop::bind(move || match props.variant.get() { FeedTabsVariant::Strip => SegmentedNavVariant::Strip, FeedTabsVariant::Open => SegmentedNavVariant::Open }))
                        .on_change(move |i: &u32| { at.set(*i); cx.emit(FeedTabsEvent::Change(*i)) })
                )
                .child(
                    icon_button().glyph(IconGlyph::Settings).label(copy::FT_TUNE()).variant(IconButtonVariant::Quiet).on_press(move || cx.emit(FeedTabsEvent::Tune))
                )
        })
    })
}
