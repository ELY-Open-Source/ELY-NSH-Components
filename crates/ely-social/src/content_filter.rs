//! 1946 ContentFilter: what to keep out of view: muted words as tags, topics to hide as chips, and how strict the filter is in steps. (compose 514165b9)

use ely_nsh_base::{ChipSelectVariant, NumberRange, SliderVariant, StackVariant, TagInputVariant, chip_select, slider, stack, tag_input};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContentFilter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContentFilterProps {
    /// The muted words.
    #[prop(default)]
    pub words: Prop<Vec<SharedString>>,
    /// The topics that can be hidden.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// How strict the filter is, 0 to 2.
    #[prop(default)]
    pub strict: Prop<f64>,
    /// Outline or accent chips.
    #[prop(default)]
    pub variant: Prop<ContentFilterVariant>,
}

/// The looks of [`ContentFilter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContentFilterVariant {
    /// Outline chips.
    #[default]
    Outline,
    /// Accent chips.
    Accent,
}

/// What a [`ContentFilter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContentFilterEvent {
    /// A word was muted.
    #[args(word)]
    Add(String),
    /// A word was unmuted.
    #[args(word)]
    Remove(u32),
    /// The hidden topics changed.
    #[args(topics)]
    Topics(Vec<String>),
    /// The strictness changed.
    #[args(strict)]
    Strict(f64),
}

/// what to keep out of view: muted words as tags, topics to hide as chips, and how strict the filter is in steps.
#[component]
pub fn ContentFilter(props: ContentFilterProps, cx: Scope<ContentFilterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let hidden = signal(Vec::<String>::new());
            stack().variant(StackVariant::Column)
                .child(
                    tag_input().label(copy::CO_WORDS()).tags(props.words).add(copy::CO_ADD()).placeholder(copy::CO_HINT()).remove(copy::CO_REMOVE()).variant(TagInputVariant::Ink)
                        .on_add(move |v: &String| cx.emit(ContentFilterEvent::Add(v.clone())))
                        .on_remove(move |i: &u32| cx.emit(ContentFilterEvent::Remove(*i)))
                )
                .child(
                    chip_select().label(copy::CO_TOPICS()).items(props.topics).value(Prop::bind(move || hidden.get().into_iter().map(SharedString::from).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { ContentFilterVariant::Outline => ChipSelectVariant::Outline, ContentFilterVariant::Accent => ChipSelectVariant::Accent }))
                        .on_change(move |v: &Vec<String>| { hidden.set(v.clone()); cx.emit(ContentFilterEvent::Topics(v.clone())) })
                )
                .child(
                    slider().label(copy::CO_STRICT()).format(copy::CO_LEVELS()).value(Prop::bind(move || vec![props.strict.get()])).range(NumberRange::new(0.0, 2.0, 1.0)).variant(SliderVariant::Steps)
                        .on_change(move |v: &Vec<f64>| cx.emit(ContentFilterEvent::Strict(v.first().copied().unwrap_or(0.0))))
                )
        })
    })
}
