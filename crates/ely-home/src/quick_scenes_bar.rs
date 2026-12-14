//! 1528 QuickScenesBar: a row of scene keys under a caption, one press each. (compose 7fde77d6)

use ely_nsh_base::{ButtonGroupVariant, StackVariant, button_group, silkscreen_label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuickScenesBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuickScenesBarProps {
    /// The scenes.
    #[prop(default)]
    pub scenes: Prop<Vec<SharedString>>,
    /// Outline or primary keys.
    #[prop(default)]
    pub variant: Prop<QuickScenesBarVariant>,
}

/// The looks of [`QuickScenesBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuickScenesBarVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Primary keys.
    Primary,
}

/// What a [`QuickScenesBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuickScenesBarEvent {
    /// A scene was run.
    #[args(index)]
    Run(u32),
}

/// a row of scene keys under a caption, one press each.
#[component]
pub fn QuickScenesBar(props: QuickScenesBarProps, cx: Scope<QuickScenesBarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    silkscreen_label().text(copy::QS_LABEL())
                )
                .child(
                    button_group().label(copy::QS_LABEL()).items(props.scenes)
                        .variant(Prop::bind(move || match props.variant.get() { QuickScenesBarVariant::Outline => ButtonGroupVariant::Outline, QuickScenesBarVariant::Primary => ButtonGroupVariant::Primary }))
                        .on_press(move |i: &u32| cx.emit(QuickScenesBarEvent::Run(*i)))
                )
        })
    })
}
