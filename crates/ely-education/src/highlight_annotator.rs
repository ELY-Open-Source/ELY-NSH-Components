//! 0940 HighlightAnnotator: marking up a passage: the words being studied lit in the passage, a field to change them, a pen colour for the marks, and the notes left on the passage as a thread. (compose 0ca0a536)

use ely_nsh_base::{ColorSwatchPickerVariant, CommentThreadVariant, HighlightVariant, Size, StackVariant, color_swatch_picker, comment_thread, highlight, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HighlightAnnotator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HighlightAnnotatorProps {
    /// The passage.
    #[prop(default)]
    pub passage: Prop<SharedString>,
    /// The words lit in it.
    #[prop(default)]
    pub marked: Prop<SharedString>,
    /// Each note's author.
    #[prop(default)]
    pub authors: Prop<Vec<SharedString>>,
    /// The notes on the passage.
    #[prop(default)]
    pub notes: Prop<Vec<SharedString>>,
    /// Each note's time.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Filled or underlined marks.
    #[prop(default)]
    pub variant: Prop<HighlightAnnotatorVariant>,
}

/// The looks of [`HighlightAnnotator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HighlightAnnotatorVariant {
    /// Filled marks.
    #[default]
    Fill,
    /// Underlined marks.
    Underline,
}

/// What a [`HighlightAnnotator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HighlightAnnotatorEvent {
    /// The marked words changed.
    #[args(words)]
    Mark(String),
    /// Another pen colour was chosen.
    #[args(colour)]
    Pen(u32),
}

/// marking up a passage: the words being studied lit in the passage, a field to change them, a pen colour for the marks, and the notes left on the passage as a thread.
#[component]
pub fn HighlightAnnotator(props: HighlightAnnotatorProps, cx: Scope<HighlightAnnotatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let words = signal(String::new());
            effect(move || words.set(props.marked.get().to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    highlight().text(props.passage).query(Prop::bind(move || SharedString::from(words.get())))
                        .variant(Prop::bind(move || match props.variant.get() { HighlightAnnotatorVariant::Fill => HighlightVariant::Fill, HighlightAnnotatorVariant::Underline => HighlightVariant::Underline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::HA_MARK()).value(props.marked).placeholder(copy::HA_MARK_HINT()).size(Size::Small).on_change(move |v: &String| { words.set(v.clone()); cx.emit(HighlightAnnotatorEvent::Mark(v.clone())) })
                        )
                        .child(
                            color_swatch_picker().label(copy::HA_PEN()).names(split(copy::HA_SWATCHES())).value(2).variant(ColorSwatchPickerVariant::Strip).size(Size::Small).on_change(move |i: &u32| cx.emit(HighlightAnnotatorEvent::Pen(*i)))
                        )
                )
                .child(
                    comment_thread().label(copy::HA_NOTES()).authors(props.authors).comments(props.notes).times(props.times).labels(split(copy::HA_THREAD())).variant(CommentThreadVariant::Thread)
                )
        })
    })
}
