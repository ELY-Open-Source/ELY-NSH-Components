//! 2541 SuggestedPrompts: prompts to start from: a heading, a card for each prompt with its topic, and a key for other ideas. (compose 20975926)

use ely_nsh_base::{ButtonVariant, CardGridVariant, HeadingVariant, Size, StackVariant, button, card_grid, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SuggestedPrompts`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SuggestedPromptsProps {
    /// Each prompt.
    #[prop(default)]
    pub prompts: Prop<Vec<SharedString>>,
    /// Each prompt's topic.
    #[prop(default)]
    pub topics: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<SuggestedPromptsVariant>,
}

/// The looks of [`SuggestedPrompts`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SuggestedPromptsVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`SuggestedPrompts`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SuggestedPromptsEvent {
    /// A prompt was picked.
    #[args(prompt)]
    Pick(u32),
    /// More ideas was pressed.
    Shuffle,
}

/// prompts to start from: a heading, a card for each prompt with its topic, and a key for other ideas.
#[component]
pub fn SuggestedPrompts(props: SuggestedPromptsProps, cx: Scope<SuggestedPromptsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::SG_TITLE()).variant(HeadingVariant::Title)
                )
                .child(
                    card_grid().label(copy::SG_TITLE()).titles(props.prompts).meta(props.topics)
                        .variant(Prop::bind(move || match props.variant.get() { SuggestedPromptsVariant::Grid => CardGridVariant::Grid, SuggestedPromptsVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| cx.emit(SuggestedPromptsEvent::Pick(*i)))
                )
                .child(
                    button().label(copy::SG_MORE()).variant(ButtonVariant::Link).size(Size::Small).on_press(move || cx.emit(SuggestedPromptsEvent::Shuffle))
                )
        })
    })
}
