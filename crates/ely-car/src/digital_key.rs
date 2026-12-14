//! 1714 DigitalKey: the phone as a key: a switch to use it, the keys that open the car, and a key to add one. (compose eaaaed5c)

use ely_nsh_base::{ListVariant, PanelVariant, Size, button, list, panel, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DigitalKey`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DigitalKeyProps {
    /// The phone works as a key.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// The keys.
    #[prop(default)]
    pub keys: Prop<Vec<SharedString>>,
    /// What each key is.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<DigitalKeyVariant>,
}

/// The looks of [`DigitalKey`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DigitalKeyVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`DigitalKey`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DigitalKeyEvent {
    /// The switch changed.
    #[args(on)]
    Change(bool),
    /// Add key was pressed.
    Add,
}

/// the phone as a key: a switch to use it, the keys that open the car, and a key to add one.
#[component]
pub fn DigitalKey(props: DigitalKeyProps, cx: Scope<DigitalKeyEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(copy::DK_TITLE()).meta(Prop::bind(move || SharedString::from(copy::DK_COUNT().replace("{n}", &props.keys.with(|k| k.len()).to_string())))).variant(PanelVariant::Ruled)
                .child(
                    switch().label(copy::DK_PHONE()).hint(copy::DK_HINT()).on(copy::DK_ON()).off(copy::DK_OFF()).checked(props.checked).on_change(move |v: &bool| cx.emit(DigitalKeyEvent::Change(*v)))
                )
                .child(
                    list().label(copy::DK_KEYS()).items(props.keys).descriptions(props.kinds).empty(copy::DK_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { DigitalKeyVariant::Rows => ListVariant::Rows, DigitalKeyVariant::Index => ListVariant::Index }))
                )
                .child(
                    button().label(copy::DK_ADD()).size(Size::Small).on_press(move || cx.emit(DigitalKeyEvent::Add))
                )
        })
    })
}
