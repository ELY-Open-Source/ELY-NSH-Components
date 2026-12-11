//! 1485 SceneSwitcher: the scenes to put on air, eight to a bank, and keys to cut or fade to the chosen scene. (compose 72cadf7e)

use ely_base::{ButtonGroupVariant, GridLabelStripVariant, Size, StackVariant, button_group, grid_label_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SceneSwitcher`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SceneSwitcherProps {
    /// The scenes.
    #[prop(default)]
    pub scenes: Prop<Vec<SharedString>>,
    /// The scene on air.
    #[prop(default)]
    pub live: Prop<u32>,
    /// Ink or bone cells.
    #[prop(default)]
    pub variant: Prop<SceneSwitcherVariant>,
}

/// The looks of [`SceneSwitcher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SceneSwitcherVariant {
    /// Ink cells.
    #[default]
    Ink,
    /// Bone cells.
    Bone,
}

/// What a [`SceneSwitcher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SceneSwitcherEvent {
    /// A scene was chosen for preview.
    #[args(scene)]
    Preview(u32),
    /// The scene went on air: 0 cut, 1 fade.
    #[args(scene, transition)]
    Take(u32, u32),
}

/// the scenes to put on air, eight to a bank, and keys to cut or fade to the chosen scene.
#[component]
pub fn SceneSwitcher(props: SceneSwitcherProps, cx: Scope<SceneSwitcherEvent>) -> impl IntoElement {
    let split = |s: &'static str| s.split(" | ").map(SharedString::from).collect::<Vec<_>>();
    let next = signal(props.live.get_untracked());
    effect(move || next.set(props.live.get()));
    stack().variant(StackVariant::Column)
        .child(
            grid_label_strip().label(copy::SW_SCENES).names(props.scenes).value(Prop::bind(move || next.get())).labels(split(copy::SW_BANK_WORDS))
                .variant(Prop::bind(move || match props.variant.get() { SceneSwitcherVariant::Ink => GridLabelStripVariant::Ink, SceneSwitcherVariant::Bone => GridLabelStripVariant::Bone }))
                .on_select(move |i: &u32| { next.set(*i); cx.emit(SceneSwitcherEvent::Preview(*i)) })
        )
        .child(
            button_group().label(copy::SW_TAKE).items(split(copy::SW_KEYS)).variant(ButtonGroupVariant::Primary).size(Size::Small).on_press(move |k: &u32| cx.emit(SceneSwitcherEvent::Take(next.get(), *k)))
        )
}
