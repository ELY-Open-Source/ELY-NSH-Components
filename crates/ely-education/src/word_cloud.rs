//! 0963 WordCloud: the words a class answers with: the prompt, each word as a tile sized by how many gave it, and a field to add one's own word. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, HeadingVariant, Size, StackVariant, TreemapVariant, button, heading, stack, text_field, treemap};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WordCloud`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WordCloudProps {
    /// The prompt.
    #[prop(default)]
    pub prompt: Prop<SharedString>,
    /// The words given.
    #[prop(default)]
    pub words: Prop<Vec<SharedString>>,
    /// How many gave each.
    #[prop(default)]
    pub counts: Prop<Vec<f64>>,
    /// Filled or outlined tiles.
    #[prop(default)]
    pub variant: Prop<WordCloudVariant>,
}

/// The looks of [`WordCloud`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WordCloudVariant {
    /// Filled tiles.
    #[default]
    Tiles,
    /// Outlined tiles.
    Outline,
}

/// What a [`WordCloud`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WordCloudEvent {
    /// A word was sent.
    #[args(word)]
    Submit(String),
}

/// the words a class answers with: the prompt, each word as a tile sized by how many gave it, and a field to add one's own word.
#[component]
pub fn WordCloud(props: WordCloudProps, cx: Scope<WordCloudEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let word = signal(String::new());
            let sent = signal(false);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.prompt).variant(HeadingVariant::Title)
                )
                .child(
                    treemap().label(copy::WC_LABEL()).items(props.words).values(props.counts).unit(copy::WC_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { WordCloudVariant::Tiles => TreemapVariant::Tiles, WordCloudVariant::Outline => TreemapVariant::Outline }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::WC_FIELD()).placeholder(copy::WC_HINT()).hint(Prop::bind(move || SharedString::from(if sent.get() { copy::WC_SENT() } else { SharedString::default() }))).size(Size::Small)
                                .on_change(move |v: &String| { word.set(v.clone()); sent.set(false) })
                        )
                        .child(
                            button().label(copy::WC_SEND()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || word.with(|w| w.trim().is_empty()) || sent.get()))
                                .on_press(move || { cx.emit(WordCloudEvent::Submit(word.with(|w| w.trim().to_string()))); sent.set(true) })
                        )
                )
        })
    })
}
