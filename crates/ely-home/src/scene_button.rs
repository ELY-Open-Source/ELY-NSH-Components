//! 1526 SceneButton: one scene on a key with a play glyph, and a note on what it sets. (compose 7fde77d6)

use ely_nsh_base::{CaptionVariant, IconGlyph, KeyCapVariant, StackVariant, caption, key_cap, stack};
use nsh_core::prelude::*;

/// The props of [`SceneButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SceneButtonProps {
    /// The scene.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// What it sets.
    #[prop(default)]
    pub detail: Prop<SharedString>,
    /// Outline or primary key.
    #[prop(default)]
    pub variant: Prop<SceneButtonVariant>,
}

/// The looks of [`SceneButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SceneButtonVariant {
    /// An outline key.
    #[default]
    Outline,
    /// A primary key.
    Primary,
}

/// What a [`SceneButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SceneButtonEvent {
    /// The scene was run.
    Run,
}

/// one scene on a key with a play glyph, and a note on what it sets.
#[component]
pub fn SceneButton(props: SceneButtonProps, cx: Scope<SceneButtonEvent>) -> impl IntoElement {
    stack().variant(StackVariant::Row)
        .child(
            key_cap().label(props.name).glyph(Some(IconGlyph::Play))
                .variant(Prop::bind(move || match props.variant.get() { SceneButtonVariant::Outline => KeyCapVariant::Outline, SceneButtonVariant::Primary => KeyCapVariant::Primary }))
                .on_press(move || cx.emit(SceneButtonEvent::Run))
        )
        .child(
            caption().text(props.detail).variant(CaptionVariant::Note)
        )
}
