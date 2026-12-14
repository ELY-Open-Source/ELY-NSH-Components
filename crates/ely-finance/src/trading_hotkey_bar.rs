//! 0395 TradingHotkeyBar: a row of trade actions, each pressed or fired by its key on the desktop.

use ely_nsh_base::{ButtonVariant, Size, StackVariant, button, stack};
use nsh_core::prelude::*;

/// One action of a [`TradingHotkeyBar`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct HotkeyAction {
    /// What the bar reports when it fires.
    pub id: SharedString,
    /// The button's label.
    pub label: SharedString,
    /// Its keystroke, as `nsh/keymap` writes it (`"f1"`, `"shift+f2"`).
    pub key: SharedString,
    /// The button's look.
    pub variant: ButtonVariant,
}

/// The props of [`TradingHotkeyBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TradingHotkeyBarProps {
    /// The actions, in order.
    pub actions: Prop<Vec<HotkeyAction>>,
    /// The buttons' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// What a [`TradingHotkeyBar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TradingHotkeyBarEvent {
    /// An action fired, by press or key.
    #[args(id)]
    Action(SharedString),
}

/// Trade actions as buttons labeled with their keys (`BUY [F1]`), keys bound while it is shown.
#[component]
pub fn TradingHotkeyBar(props: TradingHotkeyBarProps, cx: Scope<TradingHotkeyBarEvent>) -> impl IntoElement {
    let buttons = dynamic(move || {
        props
            .actions
            .get()
            .into_iter()
            .map(|action| {
                let id = action.id.clone();
                on_key(&action.key, move |_| cx.emit(TradingHotkeyBarEvent::Action(id.clone())));
                let id = action.id.clone();
                button()
                    .label(format!("{} [{}]", action.label, action.key.to_uppercase()))
                    .variant(action.variant)
                    .size(props.size)
                    .on_press(move || cx.emit(TradingHotkeyBarEvent::Action(id.clone())))
            })
            .collect::<Vec<_>>()
    });
    stack().variant(StackVariant::Row).size(props.size).child(buttons)
}
