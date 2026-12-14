//! 1344 TagFilter: narrowing a sound library by tags: chips per tag, your own tags to add, how many sounds match, and a key to clear the filter. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, ChipSelectVariant, Size, StackVariant, TextVariant, button, chip_select, stack, tag_input, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TagFilter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TagFilterProps {
    /// The library's tags.
    #[prop(default)]
    pub tags: Prop<Vec<SharedString>>,
    /// The tags chosen.
    #[prop(default)]
    pub chosen: Prop<Vec<SharedString>>,
    /// Your own tags.
    #[prop(default)]
    pub custom: Prop<Vec<SharedString>>,
    /// How many sounds match.
    #[prop(default)]
    pub matches: Prop<u32>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<TagFilterVariant>,
}

/// The looks of [`TagFilter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TagFilterVariant {
    /// Outlined chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`TagFilter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TagFilterEvent {
    /// The chosen tags changed.
    #[args(tags)]
    Change(Vec<String>),
    /// A tag was added.
    #[args(tag)]
    Add(String),
    /// The filter was cleared.
    Clear,
}

/// narrowing a sound library by tags: chips per tag, your own tags to add, how many sounds match, and a key to clear the filter.
#[component]
pub fn TagFilter(props: TagFilterProps, cx: Scope<TagFilterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(props.chosen.get_untracked());
            effect(move || picked.set(props.chosen.get()));
            stack().variant(StackVariant::Column)
                .child(
                    chip_select().label(copy::TF_TAGS()).items(props.tags).value(Prop::bind(move || picked.get())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TagFilterVariant::Outline => ChipSelectVariant::Outline, TagFilterVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| { picked.set(v.iter().map(|x| SharedString::from(x.clone())).collect()); cx.emit(TagFilterEvent::Change(v.clone())) })
                )
                .child(
                    tag_input().label(copy::TF_MINE()).tags(props.custom).add(copy::TF_ADD()).placeholder(copy::TF_HINT()).remove(copy::TF_REMOVE()).size(Size::Small).on_add(move |t: &String| cx.emit(TagFilterEvent::Add(t.clone())))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::TF_COUNT().replace("{n}", &props.matches.get().to_string()))))
                        )
                        .child(
                            button().label(copy::TF_CLEAR()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { picked.set(vec![]); cx.emit(TagFilterEvent::Clear) })
                        )
                )
        })
    })
}
