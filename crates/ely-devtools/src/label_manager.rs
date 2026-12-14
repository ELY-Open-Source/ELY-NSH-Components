//! 1174 LabelManager: a repository's labels: the labels as chips with remove keys, a field to add one, the swatch it will wear, and a line on how labels are used. (compose 849b3d11)

use ely_nsh_base::{ColorSwatchPickerVariant, Size, StackVariant, TagInputVariant, TextVariant, color_swatch_picker, stack, tag_input, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LabelManager`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LabelManagerProps {
    /// The labels.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Outline, ink or accent chips.
    #[prop(default)]
    pub variant: Prop<LabelManagerVariant>,
}

/// The looks of [`LabelManager`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LabelManagerVariant {
    /// Outlined chips.
    #[default]
    Outline,
    /// Ink chips.
    Ink,
    /// Accent chips.
    Accent,
}

/// What a [`LabelManager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LabelManagerEvent {
    /// A label was added with a swatch index.
    #[args(name, color)]
    Add(String, u32),
    /// A label was removed: its index.
    #[args(label)]
    Remove(u32),
}

/// a repository's labels: the labels as chips with remove keys, a field to add one, the swatch it will wear, and a line on how labels are used.
#[component]
pub fn LabelManager(props: LabelManagerProps, cx: Scope<LabelManagerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let color = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    tag_input().label(copy::LM_LABEL()).tags(props.names).add(copy::LM_ADD()).placeholder(copy::LM_HINT()).remove(copy::LM_REMOVE()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { LabelManagerVariant::Outline => TagInputVariant::Outline, LabelManagerVariant::Ink => TagInputVariant::Ink, LabelManagerVariant::Accent => TagInputVariant::Accent }))
                        .on_add(move |t: &String| cx.emit(LabelManagerEvent::Add(t.clone(), color.get())))
                        .on_remove(move |i: &u32| cx.emit(LabelManagerEvent::Remove(*i)))
                )
                .child(
                    color_swatch_picker().label(copy::LM_COLOR()).names(split(copy::LM_SWATCHES())).value(Prop::bind(move || color.get())).variant(ColorSwatchPickerVariant::Strip).size(Size::Small).on_change(move |i: &u32| color.set(*i))
                )
                .child(
                    text().variant(TextVariant::Muted).text(copy::LM_NOTE())
                )
        })
    })
}
