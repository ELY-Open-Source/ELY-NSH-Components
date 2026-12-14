//! 0619 TrendingTags: what shoppers search most right now as ranked tags, the rank on a badge and the rising ones lit; a tag runs its search. (compose bb3b4726)

use ely_nsh_base::{BadgeVariant, ButtonVariant, HeadingVariant, LedIndicatorVariant, Size, StackVariant, badge, button, heading, led_indicator, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TrendingTags`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TrendingTagsProps {
    /// The trending searches, most first.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// The tags climbing fastest.
    #[prop(default)]
    pub rising: Prop<Vec<u32>>,
    /// Accent or ink rank badges.
    #[prop(default)]
    pub variant: Prop<TrendingTagsVariant>,
}

/// The looks of [`TrendingTags`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TrendingTagsVariant {
    /// Accent badges.
    #[default]
    Accent,
    /// Ink badges.
    Ink,
}

/// What a [`TrendingTags`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TrendingTagsEvent {
    /// A tag's search was run.
    #[args(index)]
    Pick(u32),
}

/// what shoppers search most right now as ranked tags, the rank on a badge and the rising ones lit; a tag runs its search.
#[component]
pub fn TrendingTags(props: TrendingTagsProps, cx: Scope<TrendingTagsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tags = dynamic(move || stack().variant(StackVariant::Fold).children(props.tags.get().into_iter().enumerate().map(|(i, tag)| {
                let up = props.rising.with(|r| r.contains(&(i as u32)));
                stack().variant(StackVariant::Row)
                    .child(badge().label(SharedString::from((i + 1).to_string())).announce(SharedString::from(copy::TT_RANK().replace("{n}", &(i + 1).to_string())))
                        .variant(match props.variant.get() { TrendingTagsVariant::Accent => BadgeVariant::Accent, TrendingTagsVariant::Ink => BadgeVariant::Ink }))
                    .child(button().label(tag).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(TrendingTagsEvent::Pick(i as u32))))
                    .child(led_indicator().label(copy::TT_RISING()).lit(up).on(copy::TT_UP()).off(copy::TT_STEADY()).variant(LedIndicatorVariant::Signal).size(Size::Small))
            })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::TT_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    tags
                )
        })
    })
}
