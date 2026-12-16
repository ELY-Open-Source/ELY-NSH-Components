//! 0943 VocabularyCard: one word to learn: the word large, how it sounds, a key that plays it, its part of speech, meaning and an example in a list, and a key that saves it to the learner's list. (compose 06b0671c)

use ely_nsh_base::{CodeVariant, DescriptionListVariant, HeadingVariant, IconButtonVariant, IconGlyph, StackVariant, ToggleChipVariant, code, description_list, heading, icon_button, stack, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`VocabularyCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct VocabularyCardProps {
    /// The word.
    #[prop(default)]
    pub word: Prop<SharedString>,
    /// How it sounds, in IPA.
    #[prop(default)]
    pub sound: Prop<SharedString>,
    /// Part of speech, meaning, example.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Whether it is on the learner's list.
    #[prop(default)]
    pub saved: Prop<bool>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<VocabularyCardVariant>,
}

/// The looks of [`VocabularyCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum VocabularyCardVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`VocabularyCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum VocabularyCardEvent {
    /// Hearing the word was asked for.
    Listen,
    /// The word was saved or removed.
    #[args(saved)]
    Save(bool),
}

/// one word to learn: the word large, how it sounds, a key that plays it, its part of speech, meaning and an example in a list, and a key that saves it to the learner's list.
#[component]
pub fn VocabularyCard(props: VocabularyCardProps, cx: Scope<VocabularyCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let kept = signal(false);
            effect(move || kept.set(props.saved.get()));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.word).variant(HeadingVariant::Display)
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Play).label(copy::VC_LISTEN()).variant(IconButtonVariant::Outline).on_press(move || cx.emit(VocabularyCardEvent::Listen))
                        )
                )
                .child(
                    code().text(props.sound).variant(CodeVariant::Muted)
                )
                .child(
                    description_list().title(copy::VC_TITLE()).terms(split(copy::VC_TERMS())).details(props.facts)
                        .variant(Prop::bind(move || match props.variant.get() { VocabularyCardVariant::Rows => DescriptionListVariant::Rows, VocabularyCardVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    toggle_chip().label(copy::VC_SAVE()).pressed(Prop::bind(move || kept.get())).variant(ToggleChipVariant::Accent).on_change(move |v: &bool| { kept.set(*v); cx.emit(VocabularyCardEvent::Save(*v)) })
                )
        })
    })
}
