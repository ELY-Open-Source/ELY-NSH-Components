//! 1590 TemplateGallery: ready-made automations by category, each with what it does, to start from. (compose 7fde77d6)

use ely_nsh_base::{ListVariant, SegmentedNavVariant, StackVariant, list, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TemplateGallery`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TemplateGalleryProps {
    /// The categories.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// The templates in each.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// The templates in the category shown.
    #[prop(default)]
    pub templates: Prop<Vec<SharedString>>,
    /// What each does.
    #[prop(default)]
    pub descriptions: Prop<Vec<SharedString>>,
    /// A strip or open bar.
    #[prop(default)]
    pub variant: Prop<TemplateGalleryVariant>,
}

/// The looks of [`TemplateGallery`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TemplateGalleryVariant {
    /// A strip.
    #[default]
    Strip,
    /// Open.
    Open,
}

/// What a [`TemplateGallery`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TemplateGalleryEvent {
    /// Another category was shown.
    #[args(index)]
    Category(u32),
    /// A template was picked.
    #[args(index)]
    Use(u32),
}

/// ready-made automations by category, each with what it does, to start from.
#[component]
pub fn TemplateGallery(props: TemplateGalleryProps, cx: Scope<TemplateGalleryEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::TG_LABEL()).items(props.categories).counts(props.counts).current(0)
                        .variant(Prop::bind(move || match props.variant.get() { TemplateGalleryVariant::Strip => SegmentedNavVariant::Strip, TemplateGalleryVariant::Open => SegmentedNavVariant::Open }))
                        .on_change(move |i: &u32| cx.emit(TemplateGalleryEvent::Category(*i)))
                )
                .child(
                    list().label(copy::TG_LIST()).items(props.templates).descriptions(props.descriptions).empty(copy::TG_EMPTY()).variant(ListVariant::Rows).on_select(move |i: &u32| cx.emit(TemplateGalleryEvent::Use(*i)))
                )
        })
    })
}
