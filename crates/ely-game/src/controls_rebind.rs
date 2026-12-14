//! 2098 ControlsRebind: the actions and their keys: each action with its key cap, a press on a cap to listen for a new key, a warning where two actions share one, and a key to restore defaults. (compose d6285785)

use ely_nsh_base::{ButtonVariant, CaptionVariant, HeadingVariant, KeyCapVariant, Size, StackVariant, button, caption, heading, key_cap, label, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ControlsRebind`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ControlsRebindProps {
    /// The actions.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// The key bound to each.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// Outline or solid caps.
    #[prop(default)]
    pub variant: Prop<ControlsRebindVariant>,
}

/// The looks of [`ControlsRebind`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ControlsRebindVariant {
    /// Outline caps.
    #[default]
    Outline,
    /// Solid caps.
    Solid,
}

/// What a [`ControlsRebind`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ControlsRebindEvent {
    /// A cap was pressed to bind a new key.
    #[args(action)]
    Listen(u32),
    /// Defaults were restored.
    Reset,
}

/// the actions and their keys: each action with its key cap, a press on a cap to listen for a new key, a warning where two actions share one, and a key to restore defaults.
#[component]
pub fn ControlsRebind(props: ControlsRebindProps, cx: Scope<ControlsRebindEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let listening = signal(u32::MAX);
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.actions.get().into_iter().enumerate().map(move |(i, a)| { let n = i as u32;
              let k = props.keys.with(|k| k.get(i).cloned().unwrap_or_default());
              let clash = props.keys.with(|all| all.iter().filter(|x| **x == k).count() > 1);
              stack().variant(StackVariant::Row)
                .child(label().text(a).note(if clash { SharedString::from(copy::KR_CLASH()) } else { SharedString::default() }))
                .child(key_cap().label(k).size(Size::Small)
                  .variant(match props.variant.get() { ControlsRebindVariant::Outline => KeyCapVariant::Outline, ControlsRebindVariant::Solid => KeyCapVariant::Primary })
                  .on_press(move || { listening.set(n); cx.emit(ControlsRebindEvent::Listen(n)) }))
                .into_element()
            }).collect::<Vec<_>>()).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::KR_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    caption().variant(CaptionVariant::Note)
                        .text(Prop::bind(move || SharedString::from(match props.actions.with(|a| a.get(listening.get() as usize).cloned()) { Some(a) => copy::KR_LISTEN().replace("{action}", &a), None => String::new() })))
                )
                .child(
                    rows
                )
                .child(
                    button().label(copy::KR_RESET()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { listening.set(u32::MAX); cx.emit(ControlsRebindEvent::Reset) })
                )
        })
    })
}
