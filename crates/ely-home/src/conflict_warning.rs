//! 1593 ConflictWarning: two automations fight over one device: a note on the clash, the two automations, and keys to keep one or edit. (compose 7fde77d6)

use ely_nsh_base::{ButtonGroupVariant, CalloutVariant, ListVariant, Size, StackVariant, button_group, callout, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConflictWarning`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConflictWarningProps {
    /// The device they fight over.
    #[prop(default)]
    pub device: Prop<SharedString>,
    /// The two automations.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// What each does to the device.
    #[prop(default)]
    pub actions: Prop<Vec<SharedString>>,
    /// A note or warning.
    #[prop(default)]
    pub variant: Prop<ConflictWarningVariant>,
}

/// The looks of [`ConflictWarning`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConflictWarningVariant {
    /// A note.
    #[default]
    Note,
    /// A warning.
    Warning,
}

/// What a [`ConflictWarning`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConflictWarningEvent {
    /// A key was pressed: 0 keep the first, 1 keep the second, 2 edit.
    #[args(choice)]
    Resolve(u32),
}

/// two automations fight over one device: a note on the clash, the two automations, and keys to keep one or edit.
#[component]
pub fn ConflictWarning(props: ConflictWarningProps, cx: Scope<ConflictWarningEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    callout().title(copy::CW_TITLE()).body(Prop::bind(move || SharedString::from(copy::CW_BODY().replace("{device}", &props.device.get()))))
                        .variant(Prop::bind(move || match props.variant.get() { ConflictWarningVariant::Note => CalloutVariant::Note, ConflictWarningVariant::Warning => CalloutVariant::Warning }))
                )
                .child(
                    list().label(copy::CW_LIST()).items(props.names).descriptions(props.actions).empty(copy::CW_EMPTY()).variant(ListVariant::Index).size(Size::Small)
                )
                .child(
                    button_group().label(copy::CW_ACTIONS()).items(split(copy::CW_KEYS())).variant(ButtonGroupVariant::Outline).size(Size::Small).on_press(move |k: &u32| cx.emit(ConflictWarningEvent::Resolve(*k)))
                )
        })
    })
}
