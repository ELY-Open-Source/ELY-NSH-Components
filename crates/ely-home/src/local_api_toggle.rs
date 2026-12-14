//! 1614 LocalApiToggle: the hub's local API: a switch to open it on the home network, and the address with a sample call to copy. (compose 7fde77d6)

use ely_nsh_base::{CodeBlockVariant, StackVariant, SwitchVariant, code_block, stack, switch};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LocalApiToggle`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LocalApiToggleProps {
    /// The local API is on.
    #[prop(default)]
    pub checked: Prop<bool>,
    /// A sample call with the address.
    #[prop(default)]
    pub sample: Prop<SharedString>,
    /// A panel or bare block.
    #[prop(default)]
    pub variant: Prop<LocalApiToggleVariant>,
}

/// The looks of [`LocalApiToggle`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LocalApiToggleVariant {
    /// A panel.
    #[default]
    Panel,
    /// Bare.
    Bare,
}

/// What a [`LocalApiToggle`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LocalApiToggleEvent {
    /// The local API was switched.
    #[args(on)]
    Change(bool),
    /// The sample was copied.
    Copy,
}

/// the hub's local API: a switch to open it on the home network, and the address with a sample call to copy.
#[component]
pub fn LocalApiToggle(props: LocalApiToggleProps, cx: Scope<LocalApiToggleEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    switch().label(copy::LP_LABEL()).hint(copy::LP_HINT()).on(copy::LP_ON()).off(copy::LP_OFF()).checked(props.checked).variant(SwitchVariant::Fill).on_change(move |v: &bool| cx.emit(LocalApiToggleEvent::Change(*v)))
                )
                .child(
                    code_block().code(props.sample).title(copy::LP_FILE()).copy(copy::LP_COPY())
                        .variant(Prop::bind(move || match props.variant.get() { LocalApiToggleVariant::Panel => CodeBlockVariant::Panel, LocalApiToggleVariant::Bare => CodeBlockVariant::Bare }))
                        .on_copy(move || cx.emit(LocalApiToggleEvent::Copy))
                )
        })
    })
}
