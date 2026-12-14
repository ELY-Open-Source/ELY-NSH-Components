//! 2017 TagsInput: a video's tags: chips with remove keys and an add field, suggested tags to add with one press, and how many of the limit are used. (compose 91068e5b)

use ely_nsh_base::{CaptionVariant, DividerVariant, Size, StackVariant, TagInputVariant, ToggleChipVariant, caption, divider, stack, tag_input, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TagsInput`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TagsInputProps {
    /// The tags.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// Tags suggested.
    #[prop(default)]
    pub suggestions: Prop<Vec<SharedString>>,
    /// The most tags.
    #[prop(default)]
    pub limit: Prop<u32>,
    /// Outline, ink or accent chips.
    #[prop(default)]
    pub variant: Prop<TagsInputVariant>,
}

/// The looks of [`TagsInput`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TagsInputVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Ink chips.
    Ink,
    /// Accent chips.
    Accent,
}

/// What a [`TagsInput`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagsInputEvent {
    /// The tags changed.
    #[args(tags)]
    Change(Vec<SharedString>),
}

/// a video's tags: chips with remove keys and an add field, suggested tags to add with one press, and how many of the limit are used.
#[component]
pub fn TagsInput(props: TagsInputProps, cx: Scope<TagsInputEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let all = signal(props.tags.get_untracked());
            effect(move || all.set(props.tags.get()));
            let keep = move |t: Vec<SharedString>| { all.set(t.clone()); cx.emit(TagsInputEvent::Change(t)) };
            let offer = dynamic(move || { let have = all.get();
              stack().variant(StackVariant::Row).children(props.suggestions.get().into_iter().filter(move |s| !have.contains(s)).map(move |s|
                toggle_chip().label(s.clone()).pressed(false).variant(ToggleChipVariant::Ink).size(Size::Small).on_change(move |_: &bool| { let mut t = all.get_untracked(); t.push(s.clone()); keep(t) }))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    tag_input().label(copy::TI_LABEL()).tags(Prop::bind(move || all.get())).add(copy::TI_ADD()).placeholder(copy::TI_HINT()).remove(copy::TI_REMOVE())
                        .variant(Prop::bind(move || match props.variant.get() { TagsInputVariant::Outline => TagInputVariant::Outline, TagsInputVariant::Ink => TagInputVariant::Ink, TagsInputVariant::Accent => TagInputVariant::Accent }))
                        .on_add(move |v: &String| { let mut t = all.get_untracked(); t.push(v.clone().into()); keep(t) })
                        .on_remove(move |i: &u32| { let mut t = all.get_untracked(); if (*i as usize) < t.len() { t.remove(*i as usize); } keep(t) })
                )
                .child(
                    caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::TI_USED().replace("{n}", &all.with(|a| a.len()).to_string()).replace("{total}", &props.limit.get().to_string()))))
                )
                .child(
                    divider().label(copy::TI_SUGGESTED()).variant(DividerVariant::Dotted)
                )
                .child(
                    offer
                )
        })
    })
}
