//! 1287 SceneLauncher: the scene column of a session: a key per scene with its tempo and signature, a lamp on the scene playing, and a key to stop all. (compose 39f40aa2)

use ely_nsh_base::{ButtonVariant, LedIndicatorVariant, Size, StackVariant, TextVariant, button, led_indicator, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SceneLauncher`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SceneLauncherProps {
    /// The scene names, top to bottom.
    #[prop(default)]
    pub scenes: Prop<Vec<SharedString>>,
    /// Each scene's tempo.
    #[prop(default)]
    pub tempos: Prop<Vec<f64>>,
    /// Each scene's signature.
    #[prop(default)]
    pub meters: Prop<Vec<SharedString>>,
    /// The scene playing, from 0.
    #[prop(default)]
    pub playing: Prop<u32>,
    /// Outline or primary keys.
    #[prop(default)]
    pub variant: Prop<SceneLauncherVariant>,
}

/// The looks of [`SceneLauncher`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SceneLauncherVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Filled keys.
    Primary,
}

/// What a [`SceneLauncher`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SceneLauncherEvent {
    /// A scene was launched.
    #[args(scene)]
    Launch(u32),
    /// Stop all was pressed.
    StopAll,
}

/// the scene column of a session: a key per scene with its tempo and signature, a lamp on the scene playing, and a key to stop all.
#[component]
pub fn SceneLauncher(props: SceneLauncherProps, cx: Scope<SceneLauncherEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let on = signal(Some(props.playing.get_untracked()));
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.scenes.get().into_iter().enumerate().map(move |(i, s)| { let i = i as u32;
                stack().variant(StackVariant::Row)
                    .child(led_indicator().label(s.clone()).lit(on.get() == Some(i)).on(copy::SL_PLAYING()).off(copy::SL_IDLE()).variant(LedIndicatorVariant::Signal).size(Size::Small))
                    .child(button().label(s).size(Size::Small).variant(match props.variant.get() { SceneLauncherVariant::Outline => ButtonVariant::Outline, SceneLauncherVariant::Primary => ButtonVariant::Primary })
                        .on_press(move || { on.set(Some(i)); cx.emit(SceneLauncherEvent::Launch(i)) }))
                    .child(text().variant(TextVariant::Muted).text(SharedString::from(copy::SL_META().replace("{tempo}", &format!("{:.0}", props.tempos.with(|t| t.get(i as usize).copied().unwrap_or(0.0)))).replace("{meter}", &props.meters.with(|m| m.get(i as usize).cloned().unwrap_or_default()))))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    rows
                )
                .child(
                    button().label(copy::SL_STOP()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { on.set(None); cx.emit(SceneLauncherEvent::StopAll) })
                )
        })
    })
}
